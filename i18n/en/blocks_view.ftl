blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } and { $more } more
    }: { $blocks_shown } { $blocks ->
        [one] block
       *[other] blocks
    } in { $places_shown } { $places ->
        [one] chunk
       *[other] chunks
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } and { $more } more
    }: nothing yet

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } and { $more } more
    }: none in this dimension
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } and { $more } more
    }: none in the part read

blocks_view-reading = { $n }% read
    .game = { $n }% read. The game is open: reading slower so as not to get in its way
    .server = { $n }% read. The server is running: reading slower so as not to get in its way

blocks_view-stopped = Stopped at { $n }%

blocks_view-more = the first { $n } on the map

blocks_view-dot = { $name }: { $shown } { $n ->
        [one] block
       *[other] blocks
    }, height { $from } to { $to }
    .one = { $name }: height { $from }

blocks_view-place = x { $x }, z { $z }, height { $from }
    .span = x { $x }, z { $z }, height { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] block
       *[other] blocks
    }, height { $from } to { $to }
    .one = height { $from }
