# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = 차원문
    .tip = 네더로 가는 차원문과 돌아오는 차원문이에요. 오른쪽 숫자는 차원문 개수예요. 지도에서 차원문을 클릭하면 어디로 이어지는지 보여 줘요.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] 네더로 가는 차원문
        [overworld] 오버월드로 가는 차원문
       *[other] 네더 차원문
    }
world_portal-looking = 차원문이 어디로 이어지는지 보는 중…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] 네더 쪽 짝: x { $x }, z { $z } 근처
       *[overworld] 오버월드 쪽 짝: x { $x }, z { $z } 근처
    }
# $x, $z: the portal the game takes there.
world_portal-found = 거기에 이미 차원문이 있어요: x { $x }, z { $z }. 게임이 그 차원문으로 데려가요
world_portal-none = 근처에 차원문이 없어요: 게임이 새로 만들어요
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] 아직 아무도 네더에 가지 않았어요. 이 차원문에 들어가면 게임이 x { $x }, z { $z } 근처에 짝을 만들어요
       *[overworld] 아직 아무도 오버월드에 가지 않았어요. 이 차원문에 들어가면 게임이 x { $x }, z { $z } 근처에 짝을 만들어요
    }
world_portal-show = 보기
    .tip = { $to ->
        [nether] 이 자리에서 네더 열기
       *[overworld] 이 자리에서 오버월드 열기
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] 네더에서 이 자리는 x { $x }, z { $z } 근처예요
       *[overworld] 오버월드에서 이 자리는 x { $x }, z { $z } 근처예요
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] 오버월드의 차원문이 여기로 이어져요
       *[nether] 네더의 차원문이 여기로 이어져요
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = 게임은 여기서 차원문을 찾아요: 각 방향으로 { $n }블록
world_portal-taken = 게임이 이 차원문으로 데려가요

## More of a portal in a chunk's card
world_portal-gone = 여기에는 이제 차원문이 없어요. Modivi가 지도를 읽은 뒤에 부서졌어요.
world_portal-one = x { $x }, y { $y }, z { $z }의 차원문
world_portal-unseen = 게임이 이 차원문을 보지 못해요. 세계 기록에 없기 때문이에요. 프로그램으로 세계를 고치면 이럴 수 있어요. 불을 껐다가 다시 붙이면 게임이 알아봐요.
world_portal-either = 그곳에 똑같이 가까운 차원문이 두 개 있어요. 게임은 둘 중 아무거나 골라요
world_portal-depends = 차원문의 어디에 서느냐에 따라 달라요:
world_portal-way = { $end ->
        [west] 서쪽 끝:
        [east] 동쪽 끝:
        [north] 북쪽 끝:
        [south] 남쪽 끝:
       *[some] 한 부분:
    } { $what ->
        [place] 그 자리의 차원문으로
        [own] 새로 만들 차원문으로
        [portal] x { $x }, y { $y }, z { $z }의 차원문으로
        [either] x { $x }, y { $y }, z { $z } 등 똑같이 가까운 두 차원문 중 하나로
       *[new] 게임이 x { $x }, z { $z }에 새로 만들어요
    }
world_portal-mine = 부술 예정
world_portal-mine-place = 고른 차원문
world_portal-mine-new = 새로 만들 차원문

## «Где строить портал», the planner
world_portal-plan = 차원문을 어디에 만들까
    .tip = 가고 오는 길이 한 쌍으로 이어지도록 차원문을 만들 곳을 보여 줘요
world_portal-plan-off = 네더 차원문은 오버월드와 네더 사이만 이어요. 엔드와 모드의 차원은 Modivi가 계산하지 않아요
world_portal-done = 완료
    .tip = ‘{ world_portal-plan }’ 닫기 (Esc)
world_portal-at = { $side ->
        [nether] 네더의 차원문
       *[overworld] 오버월드의 차원문
    }
world_portal-field = { $of ->
        [own] 새로 만들 차원문, { $k }
       *[place] 자리, { $k }
    }
world_portal-field-y = 차원문에 섰을 때 발의 높이(입구의 맨 아래 줄). F3 화면의 Y와 같아요
world_portal-copy = 복사
world_portal-copied = 복사했어요
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = 또는 차원문 고르기
world_portal-pick-row = x { $x }, z { $z }: { $n }블록
world_portal-ready = 이미 있는 차원문 { $w } × { $h }, { $axis } 방향
world_portal-road = { $side ->
        [nether] { $from ->
            [player] 플레이어에게서: 네더로 { $nether }블록, 오버월드로는 { $walk }블록이에요
           *[spawn] 스폰 지점에서: 네더로 { $nether }블록, 오버월드로는 { $walk }블록이에요
        }
       *[overworld] { $from ->
            [player] 플레이어에게서: 걸어서 { $walk }블록, 네더로 가면 약 { $nether }블록
           *[spawn] 스폰 지점에서: 걸어서 { $walk }블록, 네더로 가면 약 { $nether }블록
        }
    }
world_portal-there-side = { $side ->
        [nether] 네더 쪽
       *[overworld] 오버월드 쪽
    }
world_portal-build = 여기에 차원문을 만드세요: x { $x }, y { $y }, z { $z }
world_portal-square = [게임이 찾는 곳](term-portal-search): 이 점을 둘러싼 { $n } × { $n } 정사각형, 높이는 상관없어요
world_portal-empty = 여기에는 차원문이 없어요. 게임이 점 옆에 새로 만들어요
world_portal-row = x { $x }, y { $y }, z { $z }의 차원문: { $to ->
        [place] 자리에서
       *[point] 점에서
    } { $n }블록{ $taken ->
        [yes] , 게임이 이걸 골라요
       *[no] {""}
    }
world_portal-break = 부술 예정
    .tip = 이 차원문이 없는 것처럼 계산하고, 없애는 방법을 알려 줘요
world_portal-own = 여기에 내가 만들기
    .tip = 이 점에 4 × 5 틀 안의 2 × 3 새 차원문을 계획에 넣어요. 위치는 입력칸이나 ‘{ world_portal-own-elsewhere }’로 옮겨요.
world_portal-along = { $axis } 방향
world_portal-floor-fair = 아직 아무도 가 보지 않은 곳이에요. 공정한 플레이에서는 Modivi가 바닥을 보여 주지 않아요
world_portal-floor-here = 바닥 위에 있어요: Y { $y }
world_portal-floor = 가까운 바닥: Y { $y }, 점보다 { $n }블록 { $way ->
        [higher] 위
       *[lower] 아래
    }
world_portal-floor-set = 바닥에 놓기
world_portal-floor-none = 점 가까이에 바닥이 없어요
world_portal-lava = 이 자리 아래에 용암이 있어요
world_portal-show-there = { $side ->
        [nether] 네더에서 보기
       *[overworld] 오버월드에서 보기
    }
world_portal-show-place = 자리 보기
world_portal-failed = 세계를 읽지 못했어요. 다시 해 볼게요
world_portal-to-there = 갈 때: { $what ->
        [place] 그 자리의 차원문으로
        [own] 새로 만들 차원문으로
        [portal] x { $x }, y { $y }, z { $z }의 차원문으로
        [either] x { $x }, y { $y }, z { $z } 등 똑같이 가까운 두 차원문 중 하나로
       *[new] 게임이 x { $x }, z { $z }에 새로 만들어요
    }
world_portal-to-there-depends = 갈 때: 차원문의 어디에 서느냐에 따라 달라요
world_portal-back-from = x { $x }, y { $y }, z { $z }의 차원문에서:
world_portal-back = 돌아올 때: { $what ->
        [place] 바로 여기로, 짝이 맞아요
        [own] 새로 만들 차원문으로. [한쪽으로만 가는 차원문](term-portal-one-way)이에요
        [portal] x { $x }, y { $y }, z { $z }의 차원문으로. [한쪽으로만 가는 차원문](term-portal-one-way)이에요
        [either] x { $x }, y { $y }, z { $z } 등 똑같이 가까운 두 차원문 중 하나로. [한쪽으로만 가는 차원문](term-portal-one-way)일 수 있어요
       *[new] 게임이 x { $x }, z { $z }에 새로 만들어요. [한쪽으로만 가는 차원문](term-portal-one-way)이에요
    }
world_portal-back-depends = 돌아올 때: 차원문의 어디에 서느냐에 따라 달라요
world_portal-pair-ok = 짝이 맞아요
world_portal-fix-build = 짝을 맞추려면 정확히 x { $x }, y { $y }, z { $z }에 차원문을 만드세요
world_portal-fix-break = 짝을 맞추려면 { $side ->
        [nether] 네더
       *[overworld] 오버월드
    }의 x { $x }, y { $y }, z { $z } 차원문을 부수세요
world_portal-fix-none = 한 번에는 짝이 맞지 않아요. 다른 자리를 해 보거나 가까운 차원문을 부수세요
world_portal-changes = 그 밖에 바뀌는 것:
world_portal-change = { $side ->
        [nether] 네더
       *[overworld] 오버월드
    }의 x { $x }, z { $z } 차원문은 { $was ->
        [place] 그 자리의 차원문
        [own] 새로 만들 차원문
        [portal] x { $ox }, z { $oz }의 차원문
        [new] 게임이 만들었을 새 차원문
       *[some] 여러 곳
    } 대신 { $will ->
        [place] 그 자리의 차원문
        [own] 새로 만들 차원문
        [portal] x { $wx }, z { $wz }의 차원문
        [new] 게임이 만들 새 차원문
       *[some] 서는 곳에 따라 다른 곳
    }으로 이어져요
world_portal-note = { $side ->
        [nether] 네더
       *[overworld] 오버월드
    }의 x { $x }, y { $y }, z { $z } 차원문 부수기
world_portal-note-way = { $how ->
        [portal] 지금은 x { $px }, z { $pz }의 차원문이 그곳으로 이어져요
        [here] 자리에서 { $n }블록
       *[near] 내 차원문이 이어질 점에서 { $n }블록
    }
world_portal-note-take = 부싯돌과 부시나 화염구, 그리고 흑요석 10개를 챙기세요. 반대쪽 차원문을 부수면 새 차원문에 불을 붙이기 전까지 돌아올 길이 없어요.
world_portal-note-pick = 틀은 다이아몬드 곡괭이나 네더라이트 곡괭이로 가장 빨리 부술 수 있어요. 블록 하나에 약 9초, 철 곡괭이로는 약 40초, 맨손으로는 약 4분이 걸려요. 모서리가 아닌 틀 블록을 아무거나 하나 부수세요.
world_portal-note-order = 먼저 내 차원문을 만들고 불을 붙인 다음 이걸 부수세요. 그러면 돌아올 길이 늘 있어요.
world_portal-saved = 모든 것은 세계를 마지막으로 저장했을 때 그대로예요. 오버월드와 네더만 계산하고, 엔드와 모드의 차원은 Modivi가 계산하지 않아요.
world_portal-live = 게임이 열려 있어요. 세계는 5분마다 저장되고, 싱글플레이에서는 일시 정지(Esc) 때도 저장돼요. 방금 불을 붙이거나 부순 차원문은 저장한 뒤에 Modivi에 보여요.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = 차원문 하나
world_portal-mode-road = 네더를 지나는 길
    .tip = 오버월드의 두 곳과 그 사이 네더를 지나는 길: 차원문을 어디에 만들지, 얼마나 가야 하는지, 어느 쪽인지
world_portal-route-end = { $n ->
        [1] 출발
       *[other] 도착
    }
world_portal-route-at = { $built ->
        [yes] 차원문: x { $x }, y { $y }, z { $z }
       *[no] 새 차원문: x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = 자세히
    .tip = 이 자리를 ‘{ world_portal-mode-one }’에서 열기: 가까운 차원문, ‘{ world_portal-break }’, 바닥, 챙길 것
world_portal-route-of = 네더를 지나는 길의 자리 { $n }
world_portal-route-pair = { $how ->
        [ok] 짝이 맞아요: 네더에서는 x { $x }, y { $y }, z { $z }
        [own] 짝이 맞아요: 네더에서는 새로 만들 차원문 x { $x }, y { $y }, z { $z }
        [new] 네더에 아직 차원문이 없어요: 게임이 x { $x }, y { $y }, z { $z }에서 16블록 안에 새로 만들어요. 정확한 자리는 미리 알 수 없어요
        [cross] 짝이 맞지 않아요: 네더에서 자리 { $other }의 차원문(x { $x }, y { $y }, z { $z })으로 가요
        [cross-back] 짝이 맞지 않아요: 돌아올 때 자리 { $other }(으)로 나와요
        [back] 짝이 맞지 않아요: 돌아올 때 x { $x }, y { $y }, z { $z }의 차원문으로 나와요. [한쪽으로만 가는 차원문](term-portal-one-way)이에요
        [back-new] 짝이 맞지 않아요: 돌아올 때 게임이 x { $x }, z { $z }에 새 차원문을 만들어요. [한쪽으로만 가는 차원문](term-portal-one-way)이에요
        [either] 네더에서는 x { $x }, y { $y }, z { $z }에 있는 똑같이 가까운 차원문 둘 중 하나: 어느 쪽일지는 미리 알 수 없어요
       *[depends] 어디로 이어질지는 차원문 안 어디에 서느냐에 따라 달라요: ‘{ world_portal-route-details }’를 보세요
    }
world_portal-route-passed = { $far ->
        [yes] 새로 만들 차원문은 게임이 찾지 못해요: 점 x { $x }, z { $z }에서 16블록보다 멀어요
       *[no] 새로 만들 차원문은 쓰이지 않아요: x { $x }, y { $y }, z { $z }의 차원문이 점에 더 가까워요
    }
world_portal-route-cross = 양 끝이 엉켜요: 네더에서 자리 1과 2의 차원문을 찾는 범위가 겹쳐요.
world_portal-route-fragile = 네더에서 자리 1과 2를 찾는 범위가 겹쳐요. 자리 { $n }의 네더 차원문이 있는 동안에는 짝이 맞아요. 부수면 자리 { $n }은(는) 자리 { $other }의 차원문으로 이어져요.
world_portal-route-edge = { $way ->
        [there] 자리 { $n }의 네더 점이 월드 경계에 닿아요: 게임이 점을 경계에 붙여요.
       *[back] 자리 { $n }의 돌아오는 길이 월드 경계에 닿아요: 게임이 점을 경계에 붙여서 짝이 맞지 않을 수 있어요.
    }
world_portal-route-title = 네더의 길
world_portal-route-straight = 곧장 { $dir ->
        [n] 북쪽
        [ne] 북동쪽
        [e] 동쪽
        [se] 남동쪽
        [s] 남쪽
        [sw] 남서쪽
        [w] 서쪽
       *[nw] 북서쪽
    }으로 { $n }블록
    .tip = F3 화면의 Facing 줄 첫 숫자가 약 { $yaw }이(가) 되도록 돌아서세요. 돌아올 때는 약 { $back }.
world_portal-route-height = { $way ->
        [up] { $n } 올라감
        [down] { $n } 내려감
       *[flat] 평평함
    }: 네더 차원문 높이는 { $a }와(과) { $b }
world_portal-route-height-unknown = 길의 높이는 네더에 차원문이 생기면 알 수 있어요
world_portal-route-axes = x와 z를 따라 { $n }블록: { $xdir ->
        [e] 동쪽
       *[w] 서쪽
    }으로 x { $x }까지, 그다음 { $zdir ->
        [s] 남쪽
       *[n] 북쪽
    }으로 z { $z }까지
world_portal-route-compare = 네더로 가면 { $k }배 짧아요: 오버월드로는 곧장 { $w }블록이에요
world_portal-route-compare-not = { $way ->
        [little] 네더로 가도 조금밖에 안 짧아요
       *[not] 네더로 가도 짧아지지 않아요
    }: 오버월드로는 곧장 { $w }블록이에요
world_portal-route-run = 달리면 약 { $fast }{ $fastm ->
        [yes] 분
       *[no] 초
    } (오버월드로는 { $slow }{ $slowm ->
        [yes] 분
       *[no] 초
    })
world_portal-route-both = 두 짝을 확실히 맞추려면 네더의 점에 딱 맞게 직접 차원문을 만드세요.
world_portal-route-build-both = 둘 다 만들기
world_portal-route-over = 오버월드로 { $n }블록
world_portal-route-overlap = 범위가 겹쳐요
world_portal-route-ok = 두 짝이 모두 맞아요
world_portal-route-bad = 자리 { $n }: 짝이 맞지 않아요

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] 자리 1을 정해요: 출발하는 곳
           *[other] 자리 2를 정해요: 가는 곳
        }
        [point-again] { $n ->
            [1] 자리 1을 다시 정해요: 출발하는 곳
           *[other] 자리 2를 다시 정해요: 가는 곳
        }
        [place] 차원문 자리를 정해요
        [place-again] 차원문 자리를 다시 정해요
        [own] { $side ->
            [nether] 네더에 내 차원문을 정해요
           *[overworld] 오버월드에 내 차원문을 정해요
        }
       *[point-own] 자리 { $n }의 내 차원문을 네더에 정해요
    }
world_portal-put-how = { $how ->
        [map] 지도나 차원문을 클릭하세요.
        [keys] 화살표로 지도를 움직이고, Enter로 가운데 십자에 놓아요.
        [square] 사각형 안을 클릭하세요: 게임이 거기서 찾아요.
        [block] 블록을 클릭하세요.
        [aim] 십자를 블록에 맞추고 클릭하거나 Enter를 누르세요.
       *[catch] 화면을 클릭하면 마우스로 둘러봐요. 그다음 십자를 블록에 맞추고 클릭하세요. 바로 Enter를 누르면 가운데 블록에 놓아요.
    } { $esc ->
        [mouse] Esc로 마우스를 풀어요.
        [again] Esc로 그대로 둬요.
       *[off] Esc로 취소해요.
    }
world_portal-put-elsewhere = { $what ->
        [point] 길의 자리는 오버월드에 정해요.
        [place] { $side ->
            [nether] 이 자리는 네더에 있어요.
           *[overworld] 이 자리는 오버월드에 있어요.
        }
       *[own] { $side ->
            [nether] 내 차원문은 네더에 정해요.
           *[overworld] 내 차원문은 오버월드에 정해요.
        }
    }
world_portal-put-here = { $at ->
        [portal] 여기: 차원문 x { $x }, y { $y }, z { $z }
        [gem] 여기: 청크 안의 차원문 x { $x }, z { $z }
        [solid] 여기: { $name }, x { $x }, y { $y }, z { $z }
        [spot] 여기: x { $x }, y { $y }, z { $z }
       *[block] 여기: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] 그대로 두었어요
       *[no] 아무것도 정하지 않았어요
    }
world_portal-again = 다시 정하기
world_portal-put-start = 정하기
world_portal-player = 플레이어 위치
    .tip = 월드를 마지막으로 저장했을 때 플레이어가 있던 곳
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = 좌표로
world_portal-typed = 좌표 { $k }
world_portal-own-elsewhere = 다른 곳에 정하기
world_portal-own-at-point = 점 x { $x }, z { $z }에
world_portal-place-word = 차원문 자리
world_portal-route-state = { $state ->
        [put] 정하는 중
        [again] 다시 정하는 중
        [wait] 자리 { $n } 다음에 정해요
       *[none] 아직 안 정했어요
    }
world_portal-route-later = 두 자리를 모두 정하면 길이 나타나요.
world_portal-route-own = 네더의 내 차원문 · 정하는 중
world_portal-route-badge = { $n ->
        [1] 자리 1, 출발하는 곳. 클릭하면 다시 정해요.
       *[other] 자리 2, 가는 곳. 클릭하면 다시 정해요.
    }
world_portal-route-click = 자리를 다시 정하려면 카드의 ‘{ world_portal-again }’를 누르거나 지도에서 그 표시를 클릭하세요. 청크 카드는 ‘{ world_portal-done }’를 누르면 돌아와요.
world_portal-click = 자리나 내 차원문은 카드의 버튼으로 다시 정해요. 청크 카드는 ‘{ world_portal-done }’를 누르면 돌아와요.
