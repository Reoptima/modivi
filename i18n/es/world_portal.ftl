# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portales
    .tip = Portales al Nether y de vuelta. El número de la derecha es cuántos hay. Haz clic en un portal del mapa para ver adónde lleva.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portal al Nether
        [overworld] Portal al Mundo superior
       *[other] Portal del Nether
    }
world_portal-looking = Mirando adónde lleva el portal…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Su pareja en el Nether: cerca de x { $x }, z { $z }
       *[overworld] Su pareja en el Mundo superior: cerca de x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Ya hay un portal allí: x { $x }, z { $z }. El juego te llevará a él
world_portal-none = No hay ningún portal cerca: el juego construirá uno nuevo
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Nadie ha estado aún en el Nether. Cuando entres en este portal, el juego construirá su pareja cerca de x { $x }, z { $z }
       *[overworld] Nadie ha estado aún en el Mundo superior. Cuando entres en este portal, el juego construirá su pareja cerca de x { $x }, z { $z }
    }
world_portal-show = Mostrar
    .tip = { $to ->
        [nether] Abrir el Nether en este lugar
       *[overworld] Abrir el Mundo superior en este lugar
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] En el Nether este lugar está cerca de x { $x }, z { $z }
       *[overworld] En el Mundo superior este lugar está cerca de x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Aquí lleva un portal del Mundo superior
       *[nether] Aquí lleva un portal del Nether
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Aquí el juego busca un portal: { $n } { $n ->
        [one] bloque
       *[other] bloques
    } hacia cada lado
world_portal-taken = El juego te llevará a este portal

## More of a portal in a chunk's card
world_portal-gone = Aquí ya no hay portal: lo rompieron después de que Modivi leyera el mapa.
world_portal-one = Portal en x { $x }, y { $y }, z { $z }
world_portal-unseen = El juego no ve este portal: no está en los registros del mundo. Pasa cuando el mundo se editó con programas. Apágalo y enciéndelo otra vez, y el juego lo verá.
world_portal-either = Allí hay dos portales igual de cerca: el juego tomará cualquiera de ellos
world_portal-depends = Depende de dónde te pongas en el portal:
world_portal-way = { $end ->
        [west] en el borde oeste:
        [east] en el borde este:
        [north] en el borde norte:
        [south] en el borde sur:
       *[some] en una parte:
    } { $what ->
        [place] al portal del lugar
        [own] a tu portal nuevo
        [portal] al portal en x { $x }, y { $y }, z { $z }
        [either] a uno de dos portales igual de cerca en x { $x }, y { $y }, z { $z }
       *[new] el juego construirá uno nuevo en x { $x }, z { $z }
    }
world_portal-mine = Lo romperé
world_portal-mine-place = Tu portal
world_portal-mine-new = Tu portal nuevo

## «Где строить портал», the planner
world_portal-plan = Dónde construir un portal
    .tip = Muestra dónde construir un portal para que lleve de ida y de vuelta, como una pareja
world_portal-plan-off = Los portales del Nether solo llevan entre el Mundo superior y el Nether: Modivi no calcula el End ni las dimensiones de mods
world_portal-done = Listo
    .tip = Cerrar “{ world_portal-plan }” (Esc)
world_portal-at = { $side ->
        [nether] Portal en el Nether
       *[overworld] Portal en el Mundo superior
    }
world_portal-field = { $of ->
        [own] Tu portal nuevo, { $k }
       *[place] Lugar, { $k }
    }
world_portal-field-y = La altura de tus pies en el portal (la fila de abajo de la abertura), como Y en la pantalla F3
world_portal-copy = Copiar
world_portal-copied = Copiado
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = O elige un portal
world_portal-pick-row = x { $x }, z { $z }: { $n } { $n ->
        [one] bloque
       *[other] bloques
    }
world_portal-ready = Portal hecho de { $w } × { $h }, a lo largo de { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Desde el jugador: { $nether } { $nether ->
                [one] bloque
               *[other] bloques
            } por el Nether; en el Mundo superior son { $walk }
           *[spawn] Desde el punto de aparición: { $nether } { $nether ->
                [one] bloque
               *[other] bloques
            } por el Nether; en el Mundo superior son { $walk }
        }
       *[overworld] { $from ->
            [player] Desde el jugador: { $walk } { $walk ->
                [one] bloque
               *[other] bloques
            } a pie o unos { $nether } por el Nether
           *[spawn] Desde el punto de aparición: { $walk } { $walk ->
                [one] bloque
               *[other] bloques
            } a pie o unos { $nether } por el Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] En el Nether
       *[overworld] En el Mundo superior
    }
world_portal-build = Construye el portal aquí: x { $x }, y { $y }, z { $z }
world_portal-square = [Dónde busca el juego](term-portal-search): un cuadrado de { $n } × { $n } alrededor de este punto, a cualquier altura
world_portal-empty = Aquí no hay portales: el juego construirá uno nuevo junto al punto
world_portal-row = Portal en x { $x }, y { $y }, z { $z }: a { $n } { $n ->
        [one] bloque
       *[other] bloques
    } { $to ->
        [place] del lugar
       *[point] del punto
    }{ $taken ->
        [yes] , el juego lo tomará
       *[no] {""}
    }
world_portal-break = Lo romperé
    .tip = Calcula como si este portal no estuviera y explica cómo quitarlo
world_portal-own = Construiré el mío aquí
    .tip = Añade al plan un portal nuevo de 2 × 3 en un marco de 4 × 5 en este punto. Muévelo con los campos o con “{ world_portal-own-elsewhere }”.
world_portal-along = A lo largo de { $axis }
world_portal-floor-fair = Ahí no ha estado nadie todavía: en juego limpio Modivi no muestra qué suelo hay
world_portal-floor-here = Está sobre el suelo: Y { $y }
world_portal-floor = Suelo cerca: Y { $y }, { $n } { $way ->
        [higher] más arriba
       *[lower] más abajo
    } que el punto
world_portal-floor-set = Poner sobre el suelo
world_portal-floor-none = No hay suelo cerca del punto
world_portal-lava = Debajo de este lugar hay lava
world_portal-show-there = { $side ->
        [nether] Mostrar en el Nether
       *[overworld] Mostrar en el Mundo superior
    }
world_portal-show-place = Mostrar el lugar
world_portal-failed = No se pudo leer el mundo: lo intentaré otra vez
world_portal-to-there = Ida: { $what ->
        [place] al portal del lugar
        [own] a tu portal nuevo
        [portal] al portal en x { $x }, y { $y }, z { $z }
        [either] a uno de dos portales igual de cerca en x { $x }, y { $y }, z { $z }
       *[new] el juego construirá uno nuevo en x { $x }, z { $z }
    }
world_portal-to-there-depends = Ida: depende de dónde te pongas en el portal
world_portal-back-from = Desde el portal en x { $x }, y { $y }, z { $z }:
world_portal-back = Vuelta: { $what ->
        [place] aquí mismo, la pareja coincide
        [own] a tu portal nuevo: es un [portal de un solo sentido](term-portal-one-way)
        [portal] al portal en x { $x }, y { $y }, z { $z }: es un [portal de un solo sentido](term-portal-one-way)
        [either] a uno de dos portales igual de cerca en x { $x }, y { $y }, z { $z }: puede ser un [portal de un solo sentido](term-portal-one-way)
       *[new] el juego construirá uno nuevo en x { $x }, z { $z }: es un [portal de un solo sentido](term-portal-one-way)
    }
world_portal-back-depends = Vuelta: depende de dónde te pongas en el portal
world_portal-pair-ok = La pareja coincide
world_portal-fix-build = Para que la pareja coincida, construye tu portal justo en x { $x }, y { $y }, z { $z }
world_portal-fix-break = Para que la pareja coincida, rompe el portal { $side ->
        [nether] del Nether
       *[overworld] del Mundo superior
    } en x { $x }, y { $y }, z { $z }
world_portal-fix-none = Con un solo paso no sale una pareja: prueba otro lugar o rompe portales cercanos
world_portal-changes = Qué más cambia:
world_portal-change = { $side ->
        [nether] El portal del Nether
       *[overworld] El portal del Mundo superior
    } en x { $x }, z { $z } llevará { $will ->
        [place] al portal del lugar
        [own] a tu portal nuevo
        [portal] al portal en x { $wx }, z { $wz }
        [new] a un portal nuevo que construirá el juego
       *[some] a sitios distintos, según dónde te pongas
    } y no { $was ->
        [place] al portal del lugar
        [own] a tu portal nuevo
        [portal] al portal en x { $ox }, z { $oz }
        [new] a un portal nuevo que construiría el juego
       *[some] a sitios distintos
    }
world_portal-note = Romper el portal { $side ->
        [nether] del Nether
       *[overworld] del Mundo superior
    } en x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] Ahora lleva a él el portal en x { $px }, z { $pz }
        [here] A { $n } { $n ->
            [one] bloque
           *[other] bloques
        } del lugar
       *[near] A { $n } { $n ->
            [one] bloque
           *[other] bloques
        } del punto al que llevará tu portal
    }
world_portal-note-take = Lleva un mechero o una carga ígnea y 10 bloques de obsidiana. Si rompes el portal del otro lado, no habrá vuelta hasta que enciendas uno nuevo.
world_portal-note-pick = Lo más rápido para romper el marco es un pico de diamante o un pico de netherita: unos 9 segundos por bloque; con un pico de hierro, unos 40 segundos, y a mano, unos 4 minutos. Rompe cualquier bloque del marco menos una esquina.
world_portal-note-order = Primero construye y enciende tu portal, luego rompe este: así siempre habrá camino de vuelta.
world_portal-saved = Todo está como en el último guardado del mundo. Solo cuentan el Mundo superior y el Nether: Modivi no calcula el End ni las dimensiones de mods.
world_portal-live = El juego está abierto: guarda el mundo cada 5 minutos y, en un jugador, también en pausa (Esc). Un portal que acabas de encender o romper, Modivi lo verá después de guardar.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Un portal
world_portal-mode-road = Camino por el Nether
    .tip = Dos lugares del Mundo superior y el camino entre ellos por el Nether: dónde construir los portales, cuánto hay que andar y hacia dónde
world_portal-route-end = { $n ->
        [1] Desde
       *[other] Hasta
    }
world_portal-route-at = { $built ->
        [yes] portal en x { $x }, y { $y }, z { $z }
       *[no] portal nuevo en x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Más
    .tip = Abrir este lugar en “{ world_portal-mode-one }”: los portales cercanos, “{ world_portal-break }”, el suelo, qué llevar
world_portal-route-of = Lugar { $n } del camino por el Nether
world_portal-route-pair = { $how ->
        [ok] La pareja coincide: en el Nether, en x { $x }, y { $y }, z { $z }
        [own] La pareja coincide: en el Nether, tu portal nuevo en x { $x }, y { $y }, z { $z }
        [new] Aún no hay portal en el Nether: el juego construirá uno a menos de 16 bloques de x { $x }, y { $y }, z { $z }. Dónde exactamente, no se puede saber antes
        [cross] La pareja no coincide: en el Nether el juego te llevará al portal del lugar { $other } en x { $x }, y { $y }, z { $z }
        [cross-back] La pareja no coincide: a la vuelta el juego te lleva al lugar { $other }
        [back] La pareja no coincide: a la vuelta el juego te lleva al portal en x { $x }, y { $y }, z { $z }: es un [portal de un solo sentido](term-portal-one-way)
        [back-new] La pareja no coincide: a la vuelta el juego construye un portal nuevo en x { $x }, z { $z }: es un [portal de un solo sentido](term-portal-one-way)
        [either] En el Nether, uno de dos portales igual de cerca en x { $x }, y { $y }, z { $z }: cuál tomará el juego, no se puede saber antes
       *[depends] Adónde lleva el portal depende de dónde te pongas en él: mira “{ world_portal-route-details }”
    }
world_portal-route-passed = { $far ->
        [yes] El juego no encontrará tu portal nuevo: está a más de 16 bloques del punto x { $x }, z { $z }
       *[no] El juego no tomará tu portal nuevo: el portal en x { $x }, y { $y }, z { $z } está más cerca del punto
    }
world_portal-route-cross = Los extremos se cruzarán: los cuadrados donde el juego busca los portales de los lugares 1 y 2 en el Nether se solapan.
world_portal-route-fragile = Los cuadrados de búsqueda de los lugares 1 y 2 en el Nether se solapan. Mientras el portal del lugar { $n } siga en el Nether, las parejas coinciden. Si lo rompes, el lugar { $n } llevará al portal del lugar { $other }.
world_portal-route-edge = { $way ->
        [there] El punto del lugar { $n } en el Nether choca con el borde del mundo: el juego lo dejará en el borde.
       *[back] La vuelta del lugar { $n } choca con el borde del mundo: el juego dejará el punto en el borde y puede que la pareja no coincida.
    }
world_portal-route-title = El camino en el Nether
world_portal-route-straight = En línea recta: { $n } { $n ->
        [one] bloque
       *[other] bloques
    } hacia el { $dir ->
        [n] norte
        [ne] noreste
        [e] este
        [se] sureste
        [s] sur
        [sw] suroeste
        [w] oeste
       *[nw] noroeste
    }
    .tip = Gírate hasta que el primer número de la línea Facing en la pantalla F3 sea más o menos { $yaw }. A la vuelta, más o menos { $back }.
world_portal-route-height = { $way ->
        [up] Sube { $n }
        [down] Baja { $n }
       *[flat] Llano
    }: los portales del Nether están a la altura { $a } y { $b }
world_portal-route-height-unknown = La altura del camino se sabrá cuando los portales del Nether estén puestos
world_portal-route-axes = Por x y z: { $n } { $n ->
        [one] bloque
       *[other] bloques
    }: hacia el { $xdir ->
        [e] este
       *[w] oeste
    } hasta x { $x }, luego hacia el { $zdir ->
        [s] sur
       *[n] norte
    } hasta z { $z }
world_portal-route-compare = Por el Nether es { $k } veces más corto: en línea recta por el Mundo superior son { $w } { $w ->
        [one] bloque
       *[other] bloques
    }
world_portal-route-compare-not = { $way ->
        [little] Por el Nether es solo un poco más corto
       *[not] Por el Nether no es más corto
    }: en línea recta por el Mundo superior son { $w } { $w ->
        [one] bloque
       *[other] bloques
    }
world_portal-route-run = Corriendo: unos { $fast } { $fastm ->
        [yes] { $fast ->
            [one] minuto
           *[other] minutos
        }
       *[no] { $fast ->
            [one] segundo
           *[other] segundos
        }
    } en vez de { $slow } { $slowm ->
        [yes] { $slow ->
            [one] minuto
           *[other] minutos
        }
       *[no] { $slow ->
            [one] segundo
           *[other] segundos
        }
    }
world_portal-route-both = Para que las dos parejas coincidan seguro, construye tus propios portales en el Nether justo en los puntos.
world_portal-route-build-both = Construiré los dos
world_portal-route-over = { $n } { $n ->
        [one] bloque
       *[other] bloques
    } por el Mundo superior
world_portal-route-overlap = Los cuadrados se solapan
world_portal-route-ok = Las dos parejas coinciden
world_portal-route-bad = Lugar { $n }: la pareja no coincide

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Pon el lugar 1: de dónde sales
           *[other] Pon el lugar 2: adónde vas
        }
        [point-again] { $n ->
            [1] Mueve el lugar 1: de dónde sales
           *[other] Mueve el lugar 2: adónde vas
        }
        [place] Pon el lugar del portal
        [place-again] Mueve el lugar del portal
        [own] { $side ->
            [nether] Pon tu propio portal en el Nether
           *[overworld] Pon tu propio portal en el Mundo superior
        }
       *[point-own] Pon tu propio portal del lugar { $n } en el Nether
    }
world_portal-put-how = { $how ->
        [map] Haz clic en el mapa o en un portal.
        [keys] Las flechas mueven el mapa; Enter lo pone en la cruz del centro.
        [square] Haz clic dentro del cuadrado: ahí lo encontrará el juego.
        [block] Haz clic en un bloque.
        [aim] Apunta la cruz a un bloque y haz clic, o pulsa Enter.
       *[catch] Haz clic en la vista para mirar con el ratón. Luego apunta la cruz a un bloque y haz clic. O pulsa Enter ya: el bloque del centro.
    } { $esc ->
        [mouse] Esc suelta el ratón.
        [again] Esc lo deja como estaba.
       *[off] Esc cancela.
    }
world_portal-put-elsewhere = { $what ->
        [point] Los lugares del camino se ponen en el Mundo superior.
        [place] { $side ->
            [nether] Este lugar está en el Nether.
           *[overworld] Este lugar está en el Mundo superior.
        }
       *[own] { $side ->
            [nether] Tu propio portal se pone en el Nether.
           *[overworld] Tu propio portal se pone en el Mundo superior.
        }
    }
world_portal-put-here = { $at ->
        [portal] Aquí: el portal en x { $x }, y { $y }, z { $z }
        [gem] Aquí: el portal del chunk en x { $x }, z { $z }
        [solid] Aquí: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Aquí: x { $x }, y { $y }, z { $z }
       *[block] Aquí: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Quedó como estaba
       *[no] No se puso nada
    }
world_portal-again = Mover
world_portal-put-start = Poner
world_portal-player = Donde está el jugador
    .tip = Donde estaba el jugador cuando se guardó el mundo por última vez
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Por coordenadas
world_portal-typed = Coordenada { $k }
world_portal-own-elsewhere = Lo pondré en otro sitio
world_portal-own-at-point = En el punto x { $x }, z { $z }
world_portal-place-word = Lugar del portal
world_portal-route-state = { $state ->
        [put] poniendo
        [again] moviendo
        [wait] después del lugar { $n }
       *[none] sin poner
    }
world_portal-route-later = El camino aparecerá cuando estén puestos los dos lugares.
world_portal-route-own = Tu propio portal en el Nether · poniendo
world_portal-route-badge = { $n ->
        [1] Lugar 1, de dónde sales. Haz clic para moverlo.
       *[other] Lugar 2, adónde vas. Haz clic para moverlo.
    }
world_portal-route-click = Para mover un lugar: “{ world_portal-again }” en la ficha o un clic en su icono del mapa. Las fichas de los chunks vuelven cuando pulses “{ world_portal-done }”.
world_portal-click = Para mover el lugar o tu propio portal, usa los botones de la ficha. Las fichas de los chunks vuelven cuando pulses “{ world_portal-done }”.
