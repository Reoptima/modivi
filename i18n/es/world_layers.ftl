# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Colores del mapa
world_layers-colors-blocks = Bloques
    .tip = El mundo visto desde arriba: hierba, agua, arena, nieve.
world_layers-colors-time = Dónde estuvieron los jugadores
    .tip = Cuanto más cálido es el color, más tiempo estuvieron aquí los jugadores. Los lugares grises: nadie se quedó allí.
world_layers-colors-age = Cuándo hubo jugadores por última vez
    .tip = Solo los lugares donde estuvieron jugadores: los claros, hace poco; los oscuros, hace mucho (según el día en que el juego guardó el lugar por última vez). Donde nadie se quedó: en gris.
world_layers-colors-size = Espacio en disco
    .tip = Cuánto espacio en disco ocupa cada chunk. Los más brillantes son los más pesados.
world_layers-colors-edges = Bordes sin terminar
    .tip = Los chunks naranjas son los que el juego solo empezó a crear, en el borde del mundo por donde pasó alguien. Se pueden quitar sin perder nada: el juego los termina cuando alguien llega.
world_layers-colors-biome = Biomas
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = En el mapa
world_layers-layer-marks = Jugadores
world_layers-layer-more-marks = Camas, muertes y puntos de referencia
world_layers-layer-opened = Cofres abiertos
    .tip = Cofres y barriles que los jugadores abrieron y vaciaron: huellas de que estuvieron aquí. El número de la derecha: en cuántos chunks los hay.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Solo se ven las que están a la altura Y { $y }
world_layers-layer-deep = Estructuras subterráneas
    .tip = Minas, ciudades antiguas, fortalezas y otras estructuras bajo tierra, con línea discontinua. Con el mapa cortado, solo se ven las estructuras a su altura, con esta casilla o sin ella.
world_layers-layer-spawners = Generadores de criaturas
    .tip = Jaulas oscuras: lugares donde aparecen criaturas. Se ven al acercar el mapa.
world_layers-layer-finds = { world-finds }
world_layers-more = Más
    .tip = Lo que se usa menos: cofres abiertos, estructuras subterráneas, generadores de criaturas.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Oculto en juego limpio
# The game's keys, as switches under «Ещё».
world_layers-f3 = Detalles junto al puntero (F3)
    .tip = Como la pantalla de depuración del juego (F3): coordenadas del bloque, chunk, archivo de región y bioma junto al puntero.
world_layers-borders = Bordes de chunks (F3+G)
    .tip = Como F3+G en el juego: la cuadrícula de chunks y los marcos de las regiones a cualquier zoom.
world_layers-in-chunks = El número de la derecha: en cuántos chunks los hay.
world_layers-closer = Acerca el mapa para verlos
world_layers-legend-little = Poco
world_layers-legend-much = Mucho
world_layers-legend-nobody = Aquí no se quedó nadie
world_layers-age-nobody = Aquí todavía no se ha quedado nadie en ningún sitio.
world_layers-legend-edge = Chunks sin terminar
world_layers-recent =
    { $days ->
        [7] Solo donde hubo alguien la última semana
        [30] Solo donde hubo alguien el último mes
        [90] Solo donde hubo alguien los últimos 3 meses
        [180] Solo donde hubo alguien el último medio año
        [365] Solo donde hubo alguien el último año
       *[all] Todos los lugares donde estuvo alguien
    }
    .tip = Muévelo a la izquierda para ver solo los lugares recientes. El resto se vuelve gris.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_layers-biome-more = Y { $n } { $n ->
        [one] bioma más
       *[other] biomas más
    }
world_layers-biome-less = Mostrar menos
world_layers-picture = Guardar el mapa como imagen (F2)
    .tip = Todo el mapa de esta dimensión, con los colores elegidos ahora, como imagen en “Descargas”.
world_layers-picture-saving = Guardando la imagen…
world_layers-picture-saved = La imagen está en “Descargas”: { $file }
world_layers-picture-none = Aquí todavía no hay nada que guardar.
world_layers-picture-failed = No se pudo guardar la imagen: { $error }
world_layers-bare = Ocultar todo lo que hay sobre el mapa (F1)
    .tip = Como F1 en el juego: se oculta todo lo que hay sobre el mapa y queda solo el mapa. Para volver: F1, Esc o el botón de la esquina del mapa.

## Under the pointer
world_layers-spawner = Generador de criaturas, altura { $y }
world_layers-group = { $name } y { $n } { $n ->
        [one] estructura más
       *[other] estructuras más
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Otras: { $n }
world_layers-group-zoom = Haz clic para acercar el mapa: cada una tendrá su propio icono

world_layers-layer-traders = { world_things-group-traders }
    .tip = Aldeanos que comercian y vendedores ambulantes. Haz clic en un icono para ver los comercios.
world_layers-layer-pets = Criaturas con nombre y mascotas
    .tip = Criaturas con etiqueta y domesticadas
