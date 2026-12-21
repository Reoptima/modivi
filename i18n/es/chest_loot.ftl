# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Ver qué hay dentro
    .tip = Modivi calcula el botín igual que lo hará el juego cuando se abra.
chest_loot-fair = En juego limpio Modivi no dice qué hay en los contenedores sin abrir. El juego limpio se apaga con el botón “Juego limpio” del mapa.
# Suspicious sand or gravel.
chest_loot-unbrushed = Todavía no se ha excavado.

## What the game will put there
chest_loot-sealed = Aún sin abrir. Cuando se abra, dentro habrá esto.
chest_loot-brushed = Si se excava con un pincel, saldrá:
chest_loot-hover = Cuando se abra, dentro habrá:
# Under a thing the game will put there.
chest_loot-coming = Aparecerá aquí cuando se abra.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Habrá: { $what }
chest_loot-nothing = Cuando se abra, no habrá nada dentro.
# The title's tip: $id, a loot table's name.
chest_loot-table = Tabla de botín: { $id }
chest_loot-anyone = Da igual quién lo abra: un jugador, una tolva o una explosión.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Calculado sin suerte. Si quien lo abre tiene el efecto Suerte, saldrá otra cosa.
chest_loot-code = { $n ->
        [one] El mod { $mods } puede añadir aquí sus propias cosas: no se muestran, y entonces el resto irá a otras casillas.
       *[other] Los mods { $mods } pueden añadir aquí sus propias cosas: no se muestran, y entonces el resto irá a otras casillas.
    }
chest_loot-code-any = { $n ->
        [one] Puede variar: { $mods } cambia el botín con su código, y en qué contenedores no se sabe por los archivos.
       *[other] Puede variar: { $mods } cambian el botín con su código, y en qué contenedores no se sabe por los archivos.
    }
chest_loot-rule = { $n ->
        [one] Puede variar: la tabla tiene una regla del mod { $mods } que Modivi no conoce.
       *[other] Puede variar: la tabla tiene reglas de los mods { $mods } que Modivi no conoce.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] La tabla de botín { $tables } está escrita para versiones antiguas: el juego se salta parte de sus reglas, y Modivi calcula igual.
       *[other] Las tablas de botín { $tables } están escritas para versiones antiguas: el juego se salta parte de sus reglas, y Modivi calcula igual.
    }
chest_loot-items = Puede variar: qué encantamientos recibe un objeto de un mod depende de sus propiedades, y no están en los archivos.
chest_loot-map = Adónde lleva el mapa lo decide el juego al abrirlo. Si no encuentra un lugar adecuado, no habrá mapa.
chest_loot-biome = Puede variar: la tabla mira el bioma, y el bioma de este lugar no se puede leer.
chest_loot-opener = Puede variar: lo que salga depende de quién lo abra.
chest_loot-world = Puede variar: lo que salga depende del mundo en el momento de abrirlo: del tiempo, la hora y las estructuras.
chest_loot-odd = Puede variar: la tabla tiene una regla que Modivi calcula de otra forma que el juego.
chest_loot-lost = { $n ->
        [one] { $n } objeto más no cabrá: el juego no lo pondrá.
       *[other] { $n } objetos más no cabrán: el juego no los pondrá.
    }
chest_loot-loose = Cómo lo repartirá el juego en las casillas no se sabe de antemano: el contenedor de un mod tiene su propio número de casillas.

## What is not known
chest_loot-seed = Qué hay dentro no se sabe de antemano: el juego lo elegirá al abrirlo.
chest_loot-seed-brushed = Qué hay en él no se sabe de antemano: el juego lo elegirá al excavarlo.
chest_loot-version = Para Minecraft { $version } Modivi aún no sabe calcular el botín de antemano.
# $id, a loot table's name.
chest_loot-missing = La tabla de botín { $id } no está ni en el juego ni en los mods: lo más probable es que quede vacío.
chest_loot-broken = Modivi no pudo leer la tabla de botín { $id }: qué hay dentro no se puede saber aquí.
# $list, things' names.
chest_loot-could = Puede contener: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] { $n } contenedor más sin abrir: ver qué hay dentro
       *[other] { $n } contenedores más sin abrir: ver qué hay dentro
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Calculando qué hay en { $n } contenedor sin abrir…
       *[other] Calculando qué hay en { $n } contenedores sin abrir…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, todavía sin abrir
chest_loot-place-brushed = Arena o grava sospechosa, todavía sin excavar
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Puede ser distinto
