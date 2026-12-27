blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } y { $more } más
    }: { $blocks_shown } { $blocks ->
        [one] bloque
       *[other] bloques
    } en { $places_shown } { $places ->
        [one] chunk
       *[other] chunks
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } y { $more } más
    }: nada todavía

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } y { $more } más
    }: no hay en esta dimensión
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } y { $more } más
    }: no hay en la parte leída

blocks_view-reading = Leído { $n } %
    .game = Leído { $n } %. El juego está abierto: leo más despacio para no molestarlo
    .server = Leído { $n } %. El servidor está iniciado: leo más despacio para no molestarlo

blocks_view-stopped = Detenido en { $n } %

blocks_view-more = en el mapa, los primeros { $n }

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] bloque
       *[other] bloques
    }, altura de { $from } a { $to }
    .one = { $name }: altura { $from }

blocks_view-place = x { $x }, z { $z }, altura { $from }
    .span = x { $x }, z { $z }, altura { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] bloque
       *[other] bloques
    }, altura de { $from } a { $to }
    .one = altura { $from }
