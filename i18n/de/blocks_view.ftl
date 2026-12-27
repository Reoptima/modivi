blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } und { $more } weitere
    }: { $blocks_shown } { $blocks ->
        [one] Block
       *[other] Blöcke
    } in { $places_shown } { $places ->
        [one] Chunk
       *[other] Chunks
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } und { $more } weitere
    }: noch nichts

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } und { $more } weitere
    }: nicht in dieser Dimension
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } und { $more } weitere
    }: nicht im gelesenen Teil

blocks_view-reading = { $n } % gelesen
    .game = { $n } % gelesen. Das Spiel ist offen: ich lese langsamer, um es nicht zu stören
    .server = { $n } % gelesen. Der Server läuft: ich lese langsamer, um ihn nicht zu stören

blocks_view-stopped = Angehalten bei { $n } %

blocks_view-more = auf der Karte die ersten { $n }

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] Block
       *[other] Blöcke
    }, Höhe { $from } bis { $to }
    .one = { $name }: Höhe { $from }

blocks_view-place = x { $x }, z { $z }, Höhe { $from }
    .span = x { $x }, z { $z }, Höhe { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] Block
       *[other] Blöcke
    }, Höhe { $from } bis { $to }
    .one = Höhe { $from }
