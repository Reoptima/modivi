blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } ほか { $more } 種類
    }：{ $places_shown } チャンクに { $blocks_shown } 個

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } ほか { $more } 種類
    }：まだ見つかっていません

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } ほか { $more } 種類
    }：このディメンションにはありません
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } ほか { $more } 種類
    }：読んだ範囲にはありません

blocks_view-reading = { $n }% 読みました
    .game = { $n }% 読みました。ゲームが開いているので、邪魔しないようにゆっくり読んでいます
    .server = { $n }% 読みました。サーバーが起動しているので、邪魔しないようにゆっくり読んでいます

blocks_view-stopped = { $n }% で止めました

blocks_view-more = 地図には最初の { $n } か所

blocks_view-dot = { $name }：{ $shown } 個、高さ { $from }～{ $to }
    .one = { $name }：高さ { $from }

blocks_view-place = x { $x }、z { $z }、高さ { $from }
    .span = x { $x }、z { $z }、高さ { $from }～{ $to }
blocks_view-dot-of = { $shown } 個、高さ { $from }～{ $to }
    .one = 高さ { $from }
