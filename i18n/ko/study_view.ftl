study_view-name = 살펴보기
    .tip = 자와 틀: 두 곳 사이에 블록이 몇 개인지, 틀 안에 무엇이 있는지, 광석이 어디 있고 무엇이 자라는지.
study_view-done = 완료
    .tip = 자와 틀 닫기 (Esc)
study_view-ruler = 자
study_view-frame = 틀
study_view-hint = { $mode ->
        [fly] 조준점을 블록에 맞추고 클릭하거나 Enter를 누르면
       *[orbit] 블록을 클릭하거나 블록을 가리키고 Enter를 누르면
    } { $what ->
        [ruler] { $step ->
            [second] 그곳이 자의 두 번째 점이 됩니다.
           *[first] 그곳이 자의 첫 번째 점이 됩니다.
        }
       *[frame] { $step ->
            [second] 그곳이 틀의 두 번째 모서리가 됩니다.
           *[first] 그곳이 틀의 첫 번째 모서리가 됩니다.
        }
    } { $mode ->
        [fly] Esc로 마우스를 풀고, Esc를 한 번 더 누르면 닫힙니다.
       *[orbit] Esc를 누르면 닫힙니다.
    }

study_view-said-point = 점: x { $x }, y { $y }, z { $z }
study_view-said-frame = 틀 { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole }.{ $tenth }
    }
study_view-point = 점 { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = 블록 두 개를 클릭하면 자가 그 사이 거리를 보여 줍니다.
study_view-diff = 차이
study_view-with-ends = 양 끝 포함 블록 수
study_view-along-x = x 방향 (동–서)
study_view-along-y = y 방향 (높이)
study_view-along-z = z 방향 (남–북)
study_view-straight = 직선 거리: { $tenth ->
        [0] { $whole }블록
       *[other] { $whole }.{ $tenth }블록
    }
study_view-copy-points = 좌표
    .tip = 두 점의 좌표 복사
study_view-go-second = 두 번째 점으로
    .tip = 3D 보기가 두 번째 점으로 이동합니다.
study_view-reset = 초기화
study_view-copied = 복사했습니다

study_view-frame-hint = 블록 두 개를 클릭하면 그것이 틀의 모서리가 됩니다. 안에 있는 것은 모두 셉니다. 바위 속도 포함합니다.
study_view-frame-second = 이제 두 번째 모서리를 클릭하세요.
study_view-size = { $x } × { $y } × { $z }, { $cells }칸
study_view-sides = 변
    .tip = 틀의 각 변을 정확한 블록 수만큼 옮기기
study_view-new = 새 틀
    .tip = 이 틀을 없애고 다른 틀 놓기
study_view-edge = 틀을 더 넓힐 수 없습니다. 불러온 블록이 거기서 끝납니다. 시점을 옮기거나 ‘{ world_map-3d-looks }’에서 더 넓은 구역을 고르세요.
study_view-reading = 안에 있는 것을 세는 중…
study_view-west = 서쪽
study_view-east = 동쪽
study_view-bottom = 아래
study_view-top = 위
study_view-north = 북쪽
study_view-south = 남쪽
study_view-less = { $side }: 한 블록 줄이기
study_view-more = { $side }: 한 블록 늘리기
study_view-handle = { $side }: 끌어서 틀의 이 변 옮기기

study_view-tab-blocks = 블록 · { $n }
study_view-tab-things = 아이템 · { $n }
study_view-tab-ore = 광석 · { $n }
study_view-tab-farm = 농장

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks }묶음
       *[other] { $stacks }묶음과 { $rest }
    }
study_view-copy-list = 목록으로 복사
    .tip = 메모나 채팅에 붙여 넣을 수 있게 목록 복사

study_view-total = 모두 { $n }블록: { $slots }칸{ $fits ->
        [1] , 인벤토리에 들어갑니다.
       *[0] , 셜커 상자 { $boxes }개입니다.
    }
study_view-blocks-note = 게임과 같은 방식으로 셉니다. 문과 침대는 두 칸에 하나, 겹친 반 블록은 두 개입니다. 공기, 물, 용암은 세지 않습니다.

study_view-holders = 틀 안의 보관함 { $n }개
study_view-things-note = 셜커 상자 안의 것도 포함합니다. 아이템을 클릭하면 틀이 그 위치를 보여 줍니다.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = 가장 많은 곳: { $at }
study_view-ore-by-height = 높이별 { $name }
study_view-ore-deep = 그중 심층암: { $n }
study_view-ore-all = 모든 광석 보기
study_view-ore-note = 틀 안에는 광석만 보입니다. 광석을 클릭하면 그것만 남고, 아래에 어느 높이에 있는지 나옵니다.

study_view-mobs = 동물과 몹
study_view-young = 새끼 { $n }
study_view-crops = 작물
study_view-ripe = 다 자람 { $n }
study_view-farm-note = 다 자란 것은 지금 수확할 수 있습니다.

study_view-saved = 모두 월드를 마지막으로 저장했을 때의 모습입니다.
