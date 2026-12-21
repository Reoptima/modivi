# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Найти: вещь, моб, постройка, x z
# Over the list while nothing is typed.
world_find-tip = Впиши, что найти, или место: 120 −340
world_find-none = Ничего не нашлось
    .text = Попробуй другое слово или место: 120 −340
world_find-reading = Мир ещё читается: потом найдётся больше
# The first line when a place is typed.
world_find-go = Перейти к x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] чанк
        [few] чанка
       *[many] чанков
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }
# Blocks to find all over the world (`world/blocks_view.rs`): only by words. «по всему миру» on the right of each.
world_find-group-blocks = Блоки
world_find-blocks-all = по всему миру
# On hovering an ore found with its deepslate twin: $name is the twin's name.
world_find-blocks-twin = Вместе с «{ $name }»
world_find-blocks-tip = Найти блок по всему миру: Modivi прочитает все чанки этого измерения, которые игра уже создала, и покажет на карте, где он лежит.
world_find-blocks-more = Ещё { $n } — уточни слово
world_find-blocks-fair = Блоки по всему миру в честной игре не ищутся
    .tip = Честная игра показывает только то, что игроки могли увидеть сами. Её выключают кнопкой «Честная игра» на карте.
world_find-blocks-stop = { common-stop }
    .tip = Найденное останется на карте
# Blocks found together (`world/blocks_view.rs`): a tick for each in the list, a line under the list as over the lists of
# mods (common-bulk-…). $keys: the keys that tick the line the arrows chose ("Ctrl+Enter").
world_find-blocks-tick = Выбрать, чтобы искать вместе с другими ({ $keys })
world_find-blocks-hint = — отметь галочками ({ $keys }), чтобы искать несколько сразу
# $n: how many blocks are ticked.
world_find-blocks-find = Искать выбранные ({ $n })
    .tip = Найти выбранные блоки по всему миру: места всех — одним списком, от ближнего к дальнему
# No more blocks are found at once than $n.
world_find-blocks-most = Больше { $n } сразу не найти
# Said by a screen reader for the block the arrows chose: $on is yes when it is ticked; $n: how many are.
world_find-said-block = { $name }, { $on ->
        [yes] с галочкой
       *[other] без галочки
    }. Выбрано: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Показаны: { $what }
# $what: structure, biome, spawner or place (of a thing, a trader or a mob); $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Ближайшее место
        [place] Ближайшее место
        [spawner] Ближайший
       *[other] Ближайшая
    }
    .tip = { $player ->
        [yes] Ближе всего к игроку
       *[other] Ближе всего к середине карты
    }
# On the plates of what finding lit, the same everywhere: the arrows to the place before and the next (round again past
# the first and the last), and which of how many the one gone to is. $player: yes when "nearest" counts from the player.
world_find-back = Предыдущее место
    .tip = { $player ->
        [yes] Чуть ближе к игроку
       *[other] Чуть ближе
    }
world_find-next = Следующее место
    .tip = { $player ->
        [yes] Чуть дальше от игрока
       *[other] Чуть дальше
    }
world_find-at = { $k } из { $n }
# Said by a screen reader after a step: $what is where it went (a place, a thing's place, what is lit), $k of $n which.
world_find-said = { $what } — { $k } из { $n }
# Said after it when the step went round: past the farthest to the nearest; .back: past the nearest to the farthest.
world_find-round = Это было самое дальнее, снова ближайшее
    .back = Это было ближайшее, теперь самое дальнее
world_find-off = Больше не показывать

## Structures: their sections by where they come from, their variants
world_find-source-game = Постройки игры
# $name: a datapack's name (its folder or file).
world_find-source-pack = Датапак «{ $name }»
world_find-source-unknown = Мод или датапак не найден
    .tip = Эти постройки остались в мире от мода или датапака, которого сейчас нет в папке игры.
# On hovering a structure whose name is made from its id.
world_find-from-id = У этой постройки нет названия в моде: оно взято из её имени в файлах.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Обычный вид
world_find-variant-n = Вариант { $n }
world_find-variant-mountain = Горы
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Лето
        [winter] Зима
        [autumn] Осень
       *[spring] Весна
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Щёлкни — покажу все такие на карте

## Things, traders and mobs
world_find-things-reading = Читаю сундуки мира: { $n } %
world_find-things-full = В мире очень много вещей: здесь не все
world_find-sells = Продают: { $name }
world_find-buys = Покупают: { $name }
# The least a trader asks, in emeralds; $many traders sell it.
world_find-from = { $many ->
        [one] за { $n } { $n ->
            [one] изумруд
            [few] изумруда
           *[many] изумрудов
        }
       *[other] от { $n } { $n ->
            [one] изумруда
           *[other] изумрудов
        }
    }
# A place, short: the block, with its height.
world_find-xyz = x { $x }, z { $z }, высота { $y }
# How far a place is from the player, in blocks.
world_find-away = в { $n } { $n ->
        [one] блоке
       *[other] блоках
    }
world_find-spot-n = { $n } шт. · { $at }
world_find-spot-price = { $n } { $n ->
        [one] изумруд
        [few] изумруда
       *[many] изумрудов
    } · { $at }
# A line among the places of a thing: those mobs hold come after the rest.
world_find-then-mobs = Дальше — у мобов, тоже от ближайшего
world_find-more-places = Ещё { $n } { $n ->
        [one] место
        [few] места
       *[many] мест
    }
world_find-more-kinds = И ещё { $n }: уточни слово

## `@`: only what comes from a mod
# The last line when `@` kept something out, and what a click on it does.
world_find-hidden = Ещё { $n } — в других модах
world_find-show-all = Показать все
# Under the tip over the list, while nothing is typed.
world_find-at-tip = Знак @ и имя мода — искать только в нём
# The funnel at the end of the field, said on hovering and by a screen reader; -of while it keeps to a mod.
world_find-funnel = { suggest-title }
world_find-funnel-of = Искать только в моде: { $name }
# What the funnel opens: a tick for each mod; .text is under the heading.
world_find-ticks = Искать только в модах
    .text = Число — сколько нашлось бы в моде
# Under the field, before the chips of the mods typed after @ and -@.
world_find-only-mods = Только из мода:
world_find-without-mods = Без мода:
# Takes away all @ and -@ typed: under the field when @ finds no mod, and under the mods to tick.
world_find-unfilter = Убрать фильтр
# A chip's cross, said on hovering and by a screen reader.
world_find-unfilter-one = Убрать фильтр: { $name }
# @ keeps to a mod that is not there; to mods nothing in the world comes from.
world_find-no-mod = Мода «{ $name }» в этом мире нет
world_find-mod-empty = В этом мире нет ничего из мода «{ $name }»
world_find-ahead = Заглянуть вперёд
    .tip = Что продадут следующие жители: посчитано по зерну мира
# $n: which of the next villagers of this profession to come to this level gets it; $price: in emeralds.
world_find-ahead-line = { $work }, { $level }, { $n }-й · { $price }
