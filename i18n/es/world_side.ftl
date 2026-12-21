# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Este mundo aún no tiene terreno: nadie ha jugado en él.

## Players and marks
world_side-players = Jugadores
world_side-player-seen = Estuvo en el juego { $when }
world_side-more = Más
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Mostrar en el mapa
world_side-player-things = Objetos
    .tip = Lo que lleva puesto y encima el jugador, y lo que tiene en el cofre de Ender
world_side-player-less = Menos
world_side-player-mode = { $mode ->
        [0] Modo supervivencia
        [1] Modo creativo
        [2] Modo aventura
        [3] Modo espectador
       *[other] Modo de juego desconocido
    }
world_side-player-played = En este mundo: { $time }
world_side-player-went = Distancia: { $km } km a pie, nadando, montando y volando
world_side-player-mined = Bloques picados: { $n }, de ellos mena de diamante: { $diamonds }
world_side-player-fights = Criaturas vencidas: { $kills }, muertes: { $deaths }
world_side-player-level = Nivel de experiencia: { $n }
world_side-marks = Marcas

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Huellas de jugadores
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Cofres abiertos: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
    .text = Cofres y barriles que alguien abrió. No es algo valioso, sino una señal de que aquí hubo jugadores: el juego pone los cofres cerrados. Recortar los deja mientras “Conservar cofres abiertos” esté marcado.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Bloques de { $x0 }, { $z0 } a { $x1 }, { $z1 }
world_side-chunk-none = Aquí no hay chunk: el juego aún no lo ha creado
world_side-chunk-later = Este lugar todavía se está leyendo
world_side-chunk-spawners = Generadores de criaturas: { $n }
world_side-chunk-opened = Cofre o barril abierto: una huella de jugadores
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Colorear el mapa: “{ $colors }”
world_side-chunk-copy = Copiar coordenadas
    .short = Copiar
    .tip = Las coordenadas del centro de este chunk: x y z. Pégalas donde quieras ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Copiado: { $x } { $z }

## Structures
world_side-structures = Estructuras

world_side-traders-chips = Elige una profesión: verás a esos comerciantes en la lista y en el mapa
