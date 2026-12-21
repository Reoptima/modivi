study_view-name = Examinar
    .tip = Una regla y un marco: cuántos bloques hay entre dos lugares, qué hay dentro del marco, dónde está la mena y qué crece.
study_view-done = Listo
    .tip = Cerrar la regla y el marco (Esc)
study_view-ruler = Regla
study_view-frame = Marco
study_view-hint = { $mode ->
        [fly] Apunta la mira a un bloque y haz clic o pulsa Enter:
       *[orbit] Haz clic en un bloque, o apunta a él y pulsa Enter:
    } { $what ->
        [ruler] { $step ->
            [second] será el segundo punto de la regla.
           *[first] será el primer punto de la regla.
        }
       *[frame] { $step ->
            [second] será la segunda esquina del marco.
           *[first] será la primera esquina del marco.
        }
    } { $mode ->
        [fly] Esc suelta el ratón; otro Esc cierra.
       *[orbit] Esc cierra.
    }

study_view-said-point = Punto: x { $x }, y { $y }, z { $z }
study_view-said-frame = Marco de { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Punto { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Haz clic en dos bloques y la regla mostrará la distancia entre ellos.
study_view-diff = Diferencia
study_view-with-ends = Bloques con los extremos
study_view-along-x = En x (este–oeste)
study_view-along-y = En y (altura)
study_view-along-z = En z (sur–norte)
study_view-straight = En línea recta: { $tenth ->
        [0] { $whole } { $whole ->
            [one] bloque
           *[other] bloques
        }
       *[other] { $whole },{ $tenth } bloques
    }
study_view-copy-points = Coordenadas
    .tip = Copiar las coordenadas de los dos puntos
study_view-go-second = Ir al segundo punto
    .tip = La vista 3D se mueve al segundo punto.
study_view-reset = Restablecer
study_view-copied = Copiado

study_view-frame-hint = Haz clic en dos bloques: serán las esquinas del marco. Se cuenta todo lo de dentro, también lo que está en la roca maciza.
study_view-frame-second = Ahora haz clic en la segunda esquina.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] casilla
       *[other] casillas
    }
study_view-sides = Lados
    .tip = Mover cada lado del marco un número exacto de bloques
study_view-new = Nuevo marco
    .tip = Quitar este marco y poner otro
study_view-edge = El marco no puede ir más allá: ahí terminan los bloques cargados. Mueve la vista o elige una zona más grande en «{ world_map-3d-looks }».
study_view-reading = Contando lo que hay dentro…
study_view-west = Oeste
study_view-east = Este
study_view-bottom = Abajo
study_view-top = Arriba
study_view-north = Norte
study_view-south = Sur
study_view-less = { $side }: un bloque menos
study_view-more = { $side }: un bloque más
study_view-handle = { $side }: arrastra para mover este lado del marco

study_view-tab-blocks = Bloques · { $n }
study_view-tab-things = Objetos · { $n }
study_view-tab-ore = Menas · { $n }
study_view-tab-farm = Granja

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] pila
           *[other] pilas
        }
       *[other] { $stacks } { $stacks ->
            [one] pila
           *[other] pilas
        } y { $rest }
    }
study_view-copy-list = Copiar como lista
    .tip = Copiar la lista para pegarla en notas o en un chat

study_view-total = En total { $n } { $n ->
        [one] bloque
       *[other] bloques
    }: { $slots } { $slots ->
        [one] espacio
       *[other] espacios
    }{ $fits ->
        [1] , cabe en el inventario.
       *[0] , son { $boxes } { $boxes ->
            [one] caja de shulker
           *[other] cajas de shulker
        }.
    }
study_view-blocks-note = Contado como en el juego: una puerta o una cama es un objeto para dos casillas, una losa doble son dos losas. El aire, el agua y la lava no cuentan.

study_view-holders = { $n } { $n ->
        [one] contenedor
       *[other] contenedores
    } en el marco
study_view-things-note = Con lo que hay dentro de las cajas de shulker. Haz clic en un objeto y el marco mostrará dónde está.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = la mayoría en { $at }
study_view-ore-by-height = { $name } por altura
study_view-ore-deep = En pizarra profunda: { $n }
study_view-ore-all = Mostrar todas las menas
study_view-ore-note = Dentro del marco solo se ve la mena. Haz clic en una mena: quedará solo ella y abajo verás a qué alturas está.

study_view-mobs = Animales y criaturas
study_view-young = { $n ->
        [one] { $n } cría
       *[other] { $n } crías
    }
study_view-crops = Cultivos
study_view-ripe = { $n ->
        [one] { $n } maduro
       *[other] { $n } maduros
    }
study_view-farm-note = Maduro quiere decir que ya se puede cosechar.

study_view-saved = Todo está como en el último guardado del mundo.
