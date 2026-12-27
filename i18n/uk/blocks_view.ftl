blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } і ще { $more }
    }: { $blocks_shown } { $blocks ->
        [one] блок
        [few] блоки
       *[many] блоків
    } у { $places_shown } { $places ->
        [one] чанку
       *[other] чанках
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } і ще { $more }
    }: поки нічого

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } і ще { $more }
    }: немає в цьому вимірі
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } і ще { $more }
    }: немає в прочитаній частині

blocks_view-reading = Прочитано { $n } %
    .game = Прочитано { $n } %. Гра відкрита: читаю повільніше, щоб їй не заважати
    .server = Прочитано { $n } %. Сервер запущений: читаю повільніше, щоб йому не заважати

blocks_view-stopped = Зупинено на { $n } %

blocks_view-more = на карті перші { $n }

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }, висота від { $from } до { $to }
    .one = { $name }: висота { $from }

blocks_view-place = x { $x }, z { $z }, висота { $from }
    .span = x { $x }, z { $z }, висота { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }, висота від { $from } до { $to }
    .one = висота { $from }
