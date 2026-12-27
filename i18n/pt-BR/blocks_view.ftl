blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } e mais { $more }
    }: { $blocks_shown } { $blocks ->
        [one] bloco
       *[other] blocos
    } em { $places_shown } { $places ->
        [one] chunk
       *[other] chunks
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } e mais { $more }
    }: nada ainda

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } e mais { $more }
    }: não há nesta dimensão
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } e mais { $more }
    }: não há na parte lida

blocks_view-reading = { $n }% lido
    .game = { $n }% lido. O jogo está aberto: estou lendo mais devagar para não atrapalhar
    .server = { $n }% lido. O servidor está iniciado: estou lendo mais devagar para não atrapalhar

blocks_view-stopped = Parado em { $n }%

blocks_view-more = no mapa, os primeiros { $n }

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] bloco
       *[other] blocos
    }, altura de { $from } a { $to }
    .one = { $name }: altura { $from }

blocks_view-place = x { $x }, z { $z }, altura { $from }
    .span = x { $x }, z { $z }, altura { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] bloco
       *[other] blocos
    }, altura de { $from } a { $to }
    .one = altura { $from }
