# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Arrastra el mapa con el ratón; la rueda lo acerca y lo aleja. Haz clic en un lugar para ver qué hay.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] bloque
       *[other] bloques
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Capas
    .tip = Los colores del mapa y qué mostrar en él
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Juego limpio
    .on = El mapa como en supervivencia: el terreno que los jugadores pudieron ver y las estructuras a las que se acercaron. El resto queda bajo la niebla; nada subterráneo ni generadores, y corte solo en el Nether. Haz clic para mostrarlo todo.
    .off = Mostrar el mapa como en supervivencia: niebla donde los jugadores no pudieron ver, sin lo subterráneo, sin generadores ni estructuras a las que no se acercaron.
# Under the pointer, over land in fair play's fog.
world_map-fog = En la niebla: los jugadores nunca vieron tan lejos
world_map-bare-back = Volver a mostrar todo sobre el mapa (F1 o Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Botones de movimiento
    .tip = Flechas, giros, subir y bajar, acercar y alejar con botones, para quien se maneja mal con el ratón o el teclado. El ratón y las teclas funcionan también sin ellos.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Ayuda
    .tip = Mostrar u ocultar la ayuda de abajo
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listas
    .tip = Jugadores, marcas, estructuras, lo valioso y huellas de jugadores
# For a screen reader: the map's name, and what is said after it.
world_map-map = Mapa del mundo
    .tip = Las flechas mueven el mapa, más y menos lo acercan y lo alejan, Inicio va al jugador, M abre la vista en 3D. Todo lo que hay en el mapa está también en “{ world_map-lists }”.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = Este mundo no tiene terreno guardado: el mapa no tiene nada que mostrar.
    .old = El terreno de este mundo está guardado en el formato de versiones muy antiguas del juego (antes de la 1.2): Modivi no puede dibujarlo.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Ir al jugador (Inicio)
    .none = No hay jugadores en esta dimensión
world_map-whole = Todo el mundo
world_map-nearer = Acercar (+)
world_map-farther = Alejar (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Mover el mapa a la izquierda (flecha izquierda)
world_map-up = Mover el mapa hacia arriba (flecha arriba)
world_map-down = Mover el mapa hacia abajo (flecha abajo)
world_map-right = Mover el mapa a la derecha (flecha derecha)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Altura
world_map-height-top = Superficie
    .tip = El terreno desde arriba, como se ve desde el cielo.
world_map-height-whole = Entero
    .tip = Todo el Nether, sin corte.
world_map-height-slice = Corte
    .tip = Muestra lo que hay debajo de esta altura, como el minimapa de Xaero en las cuevas.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Vista en 3D (M): la zona alrededor del chunk elegido (prueba)
    .back = Volver al mapa (M o Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Parte del mundo en 3D
    .tip = Las flechas y W A S D la mueven, Q y E la giran, R y F la inclinan, más y menos la acercan y la alejan, C mira más cerca, M o Esc vuelve al mapa.
# Along the view's bottom.
world_map-3d-hint = Arrastra para moverla y con el botón derecho para girarla; la rueda la acerca y la aleja. C mira más cerca, M vuelve al mapa.
world_map-3d-making = Montando la zona…
world_map-3d-empty = Aquí no hay terreno guardado: no hay nada que mostrar.
world_map-3d-unsupported = La tarjeta gráfica de este ordenador no puede mostrar la vista en 3D.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Mostrar una zona de { $n } × { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Girar a la izquierda (Q)
world_map-3d-right = Girar a la derecha (E)
world_map-3d-up = Ver desde arriba (R)
world_map-3d-down = Ver de lado (F)
world_map-3d-move-left = Mover a la izquierda (flecha izquierda o A)
world_map-3d-move-ahead = Mover hacia delante (flecha arriba o W)
world_map-3d-move-back = Mover hacia atrás (flecha abajo o S)
world_map-3d-move-right = Mover a la derecha (flecha derecha o D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Distancia
    .tip = El terreno de alrededor se ve a unos { $n } { $n ->
        [one] bloque
       *[other] bloques
    } en cada dirección. Cuanto más cerca, más fácil para la tarjeta gráfica.
world_map-3d-reach-near = Cerca
world_map-3d-reach-middle = Media
world_map-3d-reach-far = Lejos
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Órbita
    .tip = La cámara gira alrededor del punto que mira
world_map-3d-fly = Volar
    .tip = Vuela tú mismo, como un espectador en el juego: W A S D, Espacio sube, Mayús baja
# A tick while flying: off, one walks.
world_map-3d-through = A través de los bloques
    .tip = Desmárcalo (o pulsa N) para volar como en Creativo: las paredes te detienen, Espacio dos veces para bajar o despegar.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Vista 3D
    .tip = El cielo y la hora del día, los gráficos bonitos, qué mostrar y la calidad.
world_map-3d-sky = Cielo
world_map-3d-show = Mostrar
world_map-3d-quality = Calidad
world_map-3d-own = Personalizada
world_map-3d-parts = Zona y distancia
world_map-3d-light-fancy = Con los gráficos bonitos la luz está siempre activada.
world_map-3d-hour-strip = Arrastra el sol: la hora del día. Las flechas mueven un cuarto de hora.
world_map-3d-saving = Ahorro
    .tip = Menos memoria y menos trabajo para la tarjeta gráfica: una zona de 8 × 8, solo el terreno cercano.
world_map-3d-usual = Normal
    .tip = Una zona de 16 × 16, todo el terreno lejano, y su parte cercana hecha de bloques.
world_map-3d-full = Completa
    .tip = Como “Normal”, y el terreno de bloques se ve mucho más lejos.
world_map-3d-size = Zona
world_map-3d-fine = Terreno lejano
    .tip = Bloques reales con texturas y árboles hasta { $n } bloques alrededor (0: solo color y altura)
world_map-3d-fine-plain = Simple
world_map-3d-fine-blocks = De bloques
world_map-3d-fine-all = De bloques, más lejos
world_map-3d-things = Criaturas y objetos
    .tip = Animales, monstruos, aldeanos, soportes, marcos, cuadros y objetos en el suelo, donde los guardó el juego.
world_map-3d-roof = Techo del Nether
    .tip = La capa de piedra base sobre todo el Nether y lo que haya encima. Sin el techo, desde arriba ves las cuevas de debajo.
world_map-3d-thing-baby = Cría
world_map-3d-thing-tame = Domesticado
world_map-3d-thing-health = Salud: { $n }
world_map-3d-thing-wears = Lleva: { $list }
world_map-3d-thing-inside = Dentro: { $list }
world_map-3d-hour = Hora del día
    .tip = Solo en esta vista: en el mundo no cambia nada.
world_map-3d-hour-plain = Siempre claro
world_map-3d-hour-world = Como en el mundo
world_map-3d-hour-dawn = Amanecer
world_map-3d-hour-noon = Día
world_map-3d-hour-dusk = Atardecer
world_map-3d-hour-night = Noche
world_map-3d-fancy = Gráficos bonitos
    .tip = Sombras del sol, luz suave, olas y reflejos, nubes, tiempo. La tarjeta gráfica trabaja mucho más y Modivi ocupa más memoria.
world_map-3d-fancy-none = La tarjeta gráfica de este ordenador no puede mostrar los gráficos bonitos.
world_map-3d-weather-clear = Despejado
world_map-3d-weather-cloudy = Nublado
world_map-3d-weather-rain = Lluvia
world_map-3d-weather-snow = Nieve
world_map-3d-shoot = Imagen de la vista sin botones, en Descargas (F2)
world_map-3d-light = Luz como en el juego
    .tip = Las antorchas, la lava y las ventanas iluminan como está guardado en el mundo. Las cuevas nunca quedan del todo a oscuras.
world_map-3d-moving = El agua, el fuego, las hojas y la hierba se mueven
    .tip = Mientras esté activado, la tarjeta gráfica trabaja todo el tiempo.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Haz clic para ver qué hay dentro
world_map-3d-chest-right = Clic derecho para ver qué hay dentro
world_map-3d-chest-player-click = Haz clic para ver qué lleva
world_map-3d-chest-player-right = Clic derecho para ver qué lleva
world_map-3d-chest-none = Aquí no hay nada que abrir.
world_map-3d-chest-player = Jugador
world_map-3d-chest-worn = Puesto
world_map-3d-chest-hand = Mano secundaria
world_map-3d-chest-carried = Inventario
world_map-3d-chest-ender = Cofre de ender
world_map-3d-chest-ender-of = Cofre de ender: { $who }
world_map-3d-chest-more = Manos y lo demás
world_map-3d-chest-taken = Ocupado: { $n } de { $all }
world_map-3d-chest-hint = Unos cuadritos en la esquina indican que hay algo dentro. Haz clic para abrirlo; Esc, para volver.
world_map-3d-chest-free = { $name }: vacío
world_map-3d-chest-look = { $name } (solo aspecto)
world_map-3d-chest-place = { $place ->
    [head] Cabeza
    [chest] Cuerpo
    [legs] Piernas
    [feet] Pies
   *[hand] Mano secundaria
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Durabilidad: { $left } de { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] bloque
       *[other] bloques
    }
world_map-3d-north = Mirar al norte
world_map-3d-surface = A la superficie
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, mirando al { $way ->
        [north] norte
        [east] este
        [south] sur
       *[west] oeste
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, mirando al { $way ->
        [north] norte
        [east] este
        [south] sur
       *[west] oeste
    }, { $speed } { $speed ->
        [one] bloque
       *[other] bloques
    } por segundo
# Buttons while flying.
world_map-3d-rise = Subir (Espacio)
world_map-3d-sink = Bajar (Mayús)
world_map-3d-faster = Más rápido (más o la rueda)
world_map-3d-slower = Más lento (menos o la rueda)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Haz clic en la vista para mirar con el ratón, Esc lo suelta. W A S D para volar, Espacio y Mayús suben y bajan, Ctrl va más rápido, la rueda cambia la velocidad, C mira más cerca, M vuelve al mapa. { $mode ->
        [through] N para volar entre bloques, como en Creativo.
       *[soars] Espacio dos veces para caminar, N para atravesar bloques.
    }
world_map-3d-walk-hint = Haz clic en la vista para mirar con el ratón, Esc lo suelta. W A S D para caminar, Espacio para saltar, Ctrl para correr, Mayús para agacharte, C para mirar más cerca, M para volver al mapa. Espacio dos veces para volar, N para atravesar bloques.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Maduro
world_map-3d-grown = Crecido al { $n } %
world_map-3d-power = Señal: { $n } de 15
world_map-3d-honey = Miel: { $n } de { $all }
world_map-3d-zoom = Mirar más cerca (mantén C; la rueda, más)
world_map-3d-gate-none = Nadie ha estado aún adonde lleva este portal: { $place }.
world_map-3d-gate-click = Haz clic para cruzar el portal
world_map-3d-gate-right = Entra volando o haz clic derecho para cruzar el portal
world_map-3d-live = El mundo está abierto en el juego: la vista se actualiza cuando el juego guarda.
    .server = El servidor está iniciado: la vista se actualiza cuando guarda el mundo.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = Aquí reaparece { $who }
world_map-3d-respawn-someone = Aquí está el punto de reaparición de alguien (no se sabe el nombre)
world_map-3d-loot = Todavía no se ha abierto: el juego pone el botín cuando se abre.
world_map-3d-empty-inside = Vacío por dentro
world_map-3d-more = …y { $n } más
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    }, { $faces } { $faces ->
        [one] cara
       *[other] caras
    }, { $pictures } { $pictures ->
        [one] textura
       *[other] texturas
    }, { $size } en la tarjeta gráfica, montado en { $ms } ms

world_map-3d-trader-right = Clic derecho para ver los comercios
