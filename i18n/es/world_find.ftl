# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Buscar: objeto, criatura, estructura, x z
# Over the list while nothing is typed.
world_find-tip = Escribe qué buscar o un lugar: 120 −340
world_find-none = No se encontró nada
    .text = Prueba otra palabra o un lugar: 120 −340
world_find-reading = El mundo aún se está leyendo: aparecerá más
# The first line when a place is typed.
world_find-go = Ir a x { $x }, z { $z }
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

world_find-group-blocks = Bloques
world_find-blocks-all = en todo el mundo
world_find-blocks-twin = Junto con “{ $name }”
world_find-blocks-tip = Buscar un bloque en todo el mundo: Modivi lee todos los chunks de esta dimensión que el juego ya creó y muestra en el mapa dónde está.
world_find-blocks-more = { $n } más: escribe una palabra más exacta
world_find-blocks-fair = En juego limpio no se buscan bloques en todo el mundo
    .tip = El juego limpio muestra solo lo que los jugadores pudieron ver por sí mismos. Se desactiva con el botón “Juego limpio” del mapa.

world_find-blocks-stop = { common-stop }
    .tip = Lo encontrado se queda en el mapa
world_find-blocks-tick = Seleccionar para buscar junto con otros ({ $keys })
world_find-blocks-hint = — marca con las casillas ({ $keys }) para buscar varios a la vez
world_find-blocks-find = Buscar los seleccionados ({ $n })
    .tip = Buscar los bloques seleccionados en todo el mundo: los lugares de todos en una sola lista, del más cercano al más lejano
world_find-blocks-most = No se pueden buscar más de { $n } a la vez
world_find-said-block = { $name }, { $on ->
        [yes] marcado
       *[other] sin marcar
    }. Seleccionados: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Mostrando: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Lugar más cercano
        [place] Lugar más cercano
        [spawner] El más cercano
       *[other] La más cercana
    }
    .tip = { $player ->
        [yes] Lo más cerca del jugador
       *[other] Lo más cerca del centro del mapa
    }
world_find-back = Lugar anterior
    .tip = { $player ->
        [yes] Un poco más cerca del jugador
       *[other] Un poco más cerca
    }
world_find-next = Lugar siguiente
    .tip = { $player ->
        [yes] Un poco más lejos del jugador
       *[other] Un poco más lejos
    }
world_find-at = { $k } de { $n }
world_find-said = { $what } — { $k } de { $n }
world_find-round = Ese era el más lejano, otra vez el más cercano
    .back = Ese era el más cercano, ahora el más lejano
world_find-off = Dejar de mostrar

## Structures: their sections by where they come from, their variants
world_find-source-game = Estructuras del juego
# $name: a datapack's name (its folder or file).
world_find-source-pack = Paquete de datos “{ $name }”
world_find-source-unknown = Mod o paquete de datos no encontrado
    .tip = Estas estructuras quedaron en el mundo de un mod o paquete de datos que ya no está en la carpeta del juego.
# On hovering a structure whose name is made from its id.
world_find-from-id = El mod no da nombre a esta estructura: se toma de su nombre en los archivos.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Normal
world_find-variant-n = Variante { $n }
world_find-variant-mountain = Montañas
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Verano
        [winter] Invierno
        [autumn] Otoño
       *[spring] Primavera
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Haz clic en una: las mostraré todas en el mapa

world_find-things-reading = Leyendo los cofres del mundo: { $n } %
world_find-things-full = Este mundo tiene muchísimos objetos: aquí no están todos
world_find-sells = Venden: { $name }
world_find-buys = Compran: { $name }
world_find-from = { $many ->
        [one] por { $n } { $n ->
            [one] esmeralda
           *[other] esmeraldas
        }
       *[other] desde { $n } { $n ->
            [one] esmeralda
           *[other] esmeraldas
        }
    }
world_find-xyz = x { $x }, z { $z }, altura { $y }
world_find-away = a { $n } { $n ->
        [one] bloque
       *[other] bloques
    }
world_find-spot-n = { $n } · { $at }
world_find-spot-price = { $n } { $n ->
        [one] esmeralda
       *[other] esmeraldas
    } · { $at }
world_find-then-mobs = Después, lo que llevan las criaturas, desde la más cercana
world_find-more-places = { $n ->
        [one] { $n } lugar más
       *[other] { $n } lugares más
    }
world_find-more-kinds = Y { $n } más: escribe una palabra más precisa
world_find-ahead = Mirar por adelantado
    .tip = Lo que venderán los próximos aldeanos, calculado a partir de la semilla del mundo
world_find-ahead-line = { $work }, { $level }, n.º { $n } · { $price }

world_find-hidden = { $n } más — en otros mods
world_find-show-all = Mostrar todo
world_find-at-tip = Escribe @ y el nombre de un mod para buscar solo en él
world_find-funnel = { suggest-title }
world_find-funnel-of = Buscar solo en un mod: { $name }
world_find-ticks = Buscar solo en mods
    .text = El número: cuánto se encontraría en el mod
world_find-only-mods = Solo del mod:
world_find-without-mods = Sin el mod:
world_find-unfilter = Quitar filtro
world_find-unfilter-one = Quitar filtro: { $name }
world_find-no-mod = En este mundo no hay ningún mod “{ $name }”
world_find-mod-empty = En este mundo no hay nada del mod “{ $name }”
