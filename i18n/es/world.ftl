# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Leyendo el mundo…
world-reading-n = Leyendo el mundo: { $done } de { $all }
world-head-land = El terreno del mundo ocupa { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Mundo de un servidor, solo para mirar. Su terreno ocupa { $size }
world-open-folder = Abrir la carpeta del mundo
world-tab-map = Mapa
# The tab's tip in a server's world.
world-map-about = El mapa del mundo desde arriba y en 3D: estructuras, jugadores, sus camas y el punto de aparición.
world-tab-advancements = Progresos
world-advancements-about = Lo que ya se ha logrado en este mundo y lo que falta: en el propio juego y en los mods, para cada jugador.
world-tab-trim = Recortar
world-tab-copies = Copias
world-copies-about = Desde una copia el mundo puede volver a ser como era. Aquí también se ven las copias hechas en el propio juego o por mods de copias de seguridad.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Mundo superior
world-dim-nether = El Nether
world-dim-end = El End

## The map's side: colours and height
world-legend-today = hoy

## Players and marks
world-player-unknown = Jugador sin nombre
world-mark-player = { $name }
world-mark-respawn = Cama o nexo de reaparición: { $name }
world-mark-death = Última muerte: { $name }
world-mark-spawn = Punto de aparición del mundo
world-mark-waypoint = Punto de referencia “{ $name }”
world-mark-xaero-death = Punto de referencia de Xaero: lugar de muerte

## What does not appear in a world by itself
world-finds = Lo valioso
    .text = Cosas que nunca aparecen solas en un mundo. Los cofres y bloques que el propio juego pone en las estructuras no cuentan: vuelven a aparecer. Recortar no toca esos lugares.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = faro
    .line = Faro
world-find-diamond = bloque de diamante
    .line = Bloque de diamante
world-find-netherite = bloque de netherita
    .line = Bloque de netherita
world-find-shulker = caja de shulker
    .line = Caja de shulker
world-find-items = cofre o barril con cosas dentro
    .line = Cofre o barril con cosas dentro
world-find-portal = portal del Nether
    .line = Portal del Nether
world-find-opened = cofre o barril abierto
    .line = Cofre o barril abierto

## Under the pointer
world-here-nobody = Aquí no estuvo ningún jugador
world-here-time = Los jugadores estuvieron aquí { $time }
world-here-unreadable = No se pudo leer este chunk: no se toca
world-here-saved = Última vez: { $when }
world-here-size = El chunk ocupa { $size }
world-here-size-big = El chunk ocupa más de 1 MB: está en un archivo .mcc propio
world-here-edge = Un chunk sin terminar: el juego solo empezó a crearlo
world-minutes = { $n } min
world-hours = { $n } h

## Structures
world-structure = { $kind ->
        [village] Aldea
        [mineshaft] Mina abandonada
        [stronghold] Fortaleza
        [fortress] Fortaleza del Nether
        [bastion] Bastión en ruinas
        [end_city] Ciudad del End
        [mansion] Mansión del bosque
        [monument] Monumento oceánico
        [temple] Templo
        [hut] Cabaña de pantano
        [igloo] Iglú
        [shipwreck] Naufragio
        [ruins] Ruinas oceánicas
        [trail_ruins] Ruinas de senderos
        [outpost] Puesto de saqueadores
        [ancient_city] Ciudad antigua
        [trial_chambers] Cámaras de desafío
        [portal] Portal en ruinas
        [treasure] Tesoro enterrado
        [fossil] Fósil del Nether
        [camp] Campamento abandonado
       *[other] Estructura
    }
world-structure-mod = { $name } ({ $mod_name })
