# Texts of src/world/blocks_view.rs: a block found all over the world, on the plate over the map and on its dots.

# $name: the block (the first of several found together); $more: how many more are found with it (0: it alone); $blocks,
# $places: how many of them there are, in how many chunks (for the words' forms); $blocks_shown, $places_shown: the same,
# written with the thousands apart.
blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } и ещё { $more }
    }: { $blocks_shown } { $blocks ->
        [one] блок
        [few] блока
       *[many] блоков
    } в { $places_shown } { $places ->
        [one] чанке
       *[other] чанках
    }
blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } и ещё { $more }
    }: пока ничего
blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } и ещё { $more }
    }: нет в этом измерении
# A search stopped before it read all: nothing in the part it read.
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } и ещё { $more }
    }: нет в прочитанной части
# How far the reading got, in percent of the dimension's region files.
blocks_view-reading = Прочитано { $n } %
    .game = Прочитано { $n } %. Игра открыта: читаю медленнее, чтобы ей не мешать
    .server = Прочитано { $n } %. Сервер запущен: читаю медленнее, чтобы ему не мешать
blocks_view-stopped = Остановлено на { $n } %
# Past so many places the rest are counted, not shown.
blocks_view-more = на карте первые { $n }
# On a dot under the pointer: $n blocks in that chunk, from height $from to $to. $shown: $n written with the thousands apart.
blocks_view-dot = { $name }: { $shown } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }, высота от { $from } до { $to }
    .one = { $name }: высота { $from }
# Where the place gone to is, under the plate's words: $x, $z, the height $from (.span: from $from to $to).
blocks_view-place = x { $x }, z { $z }, высота { $from }
    .span = x { $x }, z { $z }, высота { $from }–{ $to }
# On a dot under the pointer while several blocks are looked for (the ones there are named above it, each on a
# line of its own): $n blocks in that chunk, from height $from to $to; $shown: $n with the thousands apart.
# .one: a single block.
blocks_view-dot-of = { $shown } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }, высота от { $from } до { $to }
    .one = высота { $from }
