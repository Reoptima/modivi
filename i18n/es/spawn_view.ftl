# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Dónde pueden aparecer monstruos
    .tip = Lugares donde el juego puede generar un monstruo: suelo adecuado, dos bloques de altura y oscuridad. La luz es la del último guardado del mundo.
spawn_view-always = Siempre: está oscuro incluso de día
spawn_view-night = Solo de noche y en tormentas
    .tip = En la superficie es casi todo el terreno. Quita la marca y quedarán las cuevas y los rincones oscuros.
spawn_view-nether = Aquí cabe un monstruo
spawn_view-end = Aquí puede aparecer un enderman
spawn_view-nether-words = En el Nether la luz casi no importa. Los piglins zombificados, los ghasts, los cubos de magma, los piglins y los hoglins aparecen también junto a la lava y las antorchas. Los esqueletos, los esqueletos del Wither y los endermen, solo donde la luz de bloques es 7 o menos.
spawn_view-unknown-dim = Modivi no conoce las reglas de esta dimensión: se muestra como en el Mundo superior.
spawn_view-peaceful = En este mundo ahora no aparecen monstruos: dificultad pacífica. Está marcado dónde aparecerían.
spawn_view-off = En este mundo ahora no aparecen monstruos: así lo dicen las reglas del juego. Está marcado dónde aparecerían.
spawn_view-old = Un mundo de una versión antigua del juego: allí los monstruos aparecían también con luz de bloques débil, hasta 7.
spawn_view-saved-minutes = { $n ->
        [0] Luz como al guardar el mundo hace un momento
        [one] Luz como al guardar el mundo hace { $n } minuto
       *[other] Luz como al guardar el mundo hace { $n } minutos
    }
spawn_view-saved-hours = { $n ->
        [one] Luz como al guardar el mundo hace { $n } hora
       *[other] Luz como al guardar el mundo hace { $n } horas
    }
spawn_view-saved-days = { $n ->
        [one] Luz como al guardar el mundo hace { $n } día
       *[other] Luz como al guardar el mundo hace { $n } días
    }
spawn_view-game-open = El juego está abierto: guarda el mundo cada 5 minutos.
    .server = El servidor está iniciado: guarda el mundo cada 5 minutos.
spawn_view-unlit = { $n ->
        [one] La luz no está calculada en { $n } [chunk](term-chunk): allí no hay nada marcado. El juego la calcula cuando alguien se acerca.
       *[other] La luz no está calculada en { $n } [chunks](term-chunk): allí no hay nada marcado. El juego la calcula cuando alguien se acerca.
    }
spawn_view-why = [Por qué aquí no está marcado](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Monstruos: siempre
spawn_view-here-night = Monstruos: solo de noche
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Acerca el mapa para ver la capa.
spawn_view-fair-cut = En el juego limpio la capa solo se ve sin corte: un corte mostraría cuevas donde los jugadores aún no han estado.
