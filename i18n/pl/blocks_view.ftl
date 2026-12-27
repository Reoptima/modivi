blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } i jeszcze { $more }
    }: { $blocks_shown } { $blocks ->
        [one] blok
        [few] bloki
       *[many] bloków
    } w { $places_shown } { $places ->
        [one] chunku
       *[other] chunkach
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } i jeszcze { $more }
    }: na razie nic

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } i jeszcze { $more }
    }: nie ma w tym wymiarze
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } i jeszcze { $more }
    }: nie ma w przeczytanej części

blocks_view-reading = Przeczytano { $n }%
    .game = Przeczytano { $n }%. Gra jest otwarta: czytam wolniej, żeby jej nie przeszkadzać
    .server = Przeczytano { $n }%. Serwer jest uruchomiony: czytam wolniej, żeby mu nie przeszkadzać

blocks_view-stopped = Zatrzymano na { $n }%

blocks_view-more = na mapie pierwsze { $n }

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }, wysokość od { $from } do { $to }
    .one = { $name }: wysokość { $from }

blocks_view-place = x { $x }, z { $z }, wysokość { $from }
    .span = x { $x }, z { $z }, wysokość { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }, wysokość od { $from } do { $to }
    .one = wysokość { $from }
