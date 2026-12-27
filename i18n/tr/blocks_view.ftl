blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } ve { $more } tane daha
    }: { $places_shown } chunk’ta { $blocks_shown } blok

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } ve { $more } tane daha
    }: henüz yok

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } ve { $more } tane daha
    }: bu boyutta yok
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } ve { $more } tane daha
    }: okunan kısımda yok

blocks_view-reading = %{ $n } okundu
    .game = %{ $n } okundu. Oyun açık: ona engel olmamak için daha yavaş okuyorum
    .server = %{ $n } okundu. Sunucu çalışıyor: ona engel olmamak için daha yavaş okuyorum

blocks_view-stopped = %{ $n } noktasında durduruldu

blocks_view-more = haritada ilk { $n } yer

blocks_view-dot = { $name }: { $shown } blok, yükseklik { $from } ile { $to } arası
    .one = { $name }: yükseklik { $from }

blocks_view-place = x { $x }, z { $z }, yükseklik { $from }
    .span = x { $x }, z { $z }, yükseklik { $from }–{ $to }
blocks_view-dot-of = { $shown } blok, yükseklik { $from } ile { $to } arası
    .one = yükseklik { $from }
