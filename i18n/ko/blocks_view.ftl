blocks_view-found = { $more ->
        [0] { $name }
       *[other] { $name } 외 { $more }종
    }: 청크 { $places_shown }개에 { $blocks_shown }개

blocks_view-not-yet = { $more ->
        [0] { $name }
       *[other] { $name } 외 { $more }종
    }: 아직 없음

blocks_view-nowhere = { $more ->
        [0] { $name }
       *[other] { $name } 외 { $more }종
    }: 이 차원에는 없어요
blocks_view-none-read = { $more ->
        [0] { $name }
       *[other] { $name } 외 { $more }종
    }: 읽은 부분에는 없어요

blocks_view-reading = { $n }% 읽음
    .game = { $n }% 읽음. 게임이 열려 있어서 방해하지 않도록 천천히 읽어요
    .server = { $n }% 읽음. 서버가 실행 중이라 방해하지 않도록 천천히 읽어요

blocks_view-stopped = { $n }%에서 멈춤

blocks_view-more = 지도에는 처음 { $n }곳

blocks_view-dot = { $name }: { $shown }개, 높이 { $from }~{ $to }
    .one = { $name }: 높이 { $from }

blocks_view-place = x { $x }, z { $z }, 높이 { $from }
    .span = x { $x }, z { $z }, 높이 { $from }~{ $to }
blocks_view-dot-of = { $shown }개, 높이 { $from }~{ $to }
    .one = 높이 { $from }
