blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } 和另外 { $more } 种
    }：{ $places_shown } 个区块里有 { $blocks_shown } 个

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } 和另外 { $more } 种
    }：暂时没有

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } 和另外 { $more } 种
    }：这个维度里没有
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } 和另外 { $more } 种
    }：已读的部分里没有

blocks_view-reading = 已读 { $n }%
    .game = 已读 { $n }%。游戏开着：读得慢一些，免得影响它
    .server = 已读 { $n }%。服务器正在运行：读得慢一些，免得影响它

blocks_view-stopped = 停在 { $n }%

blocks_view-more = 地图上只显示前 { $n } 处

blocks_view-dot = { $name }：{ $shown } 个，高度 { $from } 到 { $to }
    .one = { $name }：高度 { $from }

blocks_view-place = x { $x }，z { $z }，高度 { $from }
    .span = x { $x }，z { $z }，高度 { $from } 到 { $to }
blocks_view-dot-of = { $shown } 个，高度 { $from } 到 { $to }
    .one = 高度 { $from }
