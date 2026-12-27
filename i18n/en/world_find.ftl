# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Find: item, mob, structure, x z
# Over the list while nothing is typed.
world_find-tip = Type what to find, or a place: 120 −340
world_find-none = Nothing found
    .text = Try another word or a place: 120 −340
world_find-reading = The world is still being read: more will turn up
# The first line when a place is typed.
world_find-go = Go to x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] chunk
       *[other] chunks
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Blocks
world_find-blocks-all = all over the world
world_find-blocks-twin = Together with “{ $name }”
world_find-blocks-tip = Find a block all over the world: Modivi reads every chunk of this dimension the game has made and shows on the map where it lies.
world_find-blocks-more = { $n } more: type a more exact word
world_find-blocks-fair = Blocks aren't searched all over the world in fair play
    .tip = Fair play shows only what players could see themselves. Switch it off with the “Fair play” button on the map.

world_find-blocks-stop = { common-stop }
    .tip = What was found stays on the map
world_find-blocks-tick = Tick to search together with others ({ $keys })
world_find-blocks-hint = — tick some ({ $keys }) to search for several at once
world_find-blocks-find = Search for the selected ({ $n })
    .tip = Find the selected blocks all over the world: the places of all of them in one list, nearest first
world_find-blocks-most = No more than { $n } can be searched for at once
world_find-said-block = { $name }, { $on ->
        [yes] ticked
       *[other] not ticked
    }. Selected: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Shown: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Nearest place
        [place] Nearest place
        [spawner] Nearest
       *[other] Nearest
    }
    .tip = { $player ->
        [yes] The closest to the player
       *[other] The closest to the middle of the map
    }
world_find-back = Previous place
    .tip = { $player ->
        [yes] A bit closer to the player
       *[other] A bit closer
    }
world_find-next = Next place
    .tip = { $player ->
        [yes] A bit farther from the player
       *[other] A bit farther
    }
world_find-at = { $k } of { $n }
world_find-said = { $what } — { $k } of { $n }
world_find-round = That was the farthest, back to the nearest
    .back = That was the nearest, now the farthest
world_find-off = Stop showing

## Structures: their sections by where they come from, their variants
world_find-source-game = The game's structures
# $name: a datapack's name (its folder or file).
world_find-source-pack = Data pack “{ $name }”
world_find-source-unknown = Mod or data pack not found
    .tip = These structures stayed in the world from a mod or data pack that is no longer in the game folder.
# On hovering a structure whose name is made from its id.
world_find-from-id = The mod gives this structure no name: it is made from its name in the files.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Plain
world_find-variant-n = Variant { $n }
world_find-variant-mountain = Mountains
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Summer
        [winter] Winter
        [autumn] Autumn
       *[spring] Spring
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Click one: I'll show them all on the map

world_find-things-reading = Reading the world's chests: { $n }%
world_find-things-full = This world has a great many items: not all of them are here
world_find-sells = Sold: { $name }
world_find-buys = Bought: { $name }
world_find-from = { $many ->
        [one] for { $n } { $n ->
            [one] emerald
           *[other] emeralds
        }
       *[other] from { $n } { $n ->
            [one] emerald
           *[other] emeralds
        }
    }
world_find-xyz = x { $x }, z { $z }, height { $y }
world_find-away = { $n } { $n ->
        [one] block
       *[other] blocks
    } away
world_find-spot-n = { $n } · { $at }
world_find-spot-price = { $n } { $n ->
        [one] emerald
       *[other] emeralds
    } · { $at }
world_find-then-mobs = Then what mobs carry, nearest first
world_find-more-places = { $n ->
        [one] { $n } more place
       *[other] { $n } more places
    }
world_find-more-kinds = And { $n } more: type a longer word
world_find-ahead = Look ahead
    .tip = What the next villagers will sell, worked out from the world's seed
world_find-ahead-line = { $work }, { $level }, no. { $n } · { $price }

world_find-hidden = { $n } more — in other mods
world_find-show-all = Show all
world_find-at-tip = Type @ and a mod's name to search only in it
world_find-funnel = { suggest-title }
world_find-funnel-of = Search only in a mod: { $name }
world_find-ticks = Search only in mods
    .text = The number: how much would be found in the mod
world_find-only-mods = Only from mod:
world_find-without-mods = Not from mod:
world_find-unfilter = Remove filter
world_find-unfilter-one = Remove filter: { $name }
world_find-no-mod = There is no mod “{ $name }” in this world
world_find-mod-empty = Nothing in this world comes from the mod “{ $name }”
