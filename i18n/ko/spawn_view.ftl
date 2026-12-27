# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = 몬스터가 생성될 수 있는 곳
    .tip = 게임이 몬스터를 생성할 수 있는 곳: 알맞은 바닥, 2블록 높이, 어둠. 밝기는 세계를 마지막으로 저장했을 때의 것이에요.
spawn_view-always = 항상: 낮에도 어두움
spawn_view-night = 밤과 뇌우 때만
    .tip = 지상에서는 거의 모든 땅이에요. 체크를 해제하면 동굴과 어두운 구석만 남아요.
spawn_view-nether = 여기에 몬스터가 들어갈 수 있음
spawn_view-end = 여기에 엔더맨이 생성될 수 있음
spawn_view-nether-words = 네더에서는 밝기가 거의 상관없어요. 좀비화 피글린, 가스트, 마그마 큐브, 피글린, 호글린은 용암과 횃불 옆에도 생성돼요. 스켈레톤, 위더 스켈레톤, 엔더맨은 블록 밝기가 7 이하인 곳에서만 생성돼요.
spawn_view-unknown-dim = Modivi는 이 차원의 규칙을 몰라요: 오버월드처럼 보여 줘요.
spawn_view-peaceful = 이 세계에서는 지금 몬스터가 생성되지 않아요: 난이도가 평화로움이에요. 생성될 곳을 표시했어요.
spawn_view-off = 이 세계에서는 지금 몬스터가 생성되지 않아요: 게임 규칙이 그렇게 정해져 있어요. 생성될 곳을 표시했어요.
spawn_view-old = 옛 버전 게임의 세계예요: 그 버전에서는 약한 블록 밝기(7까지)에서도 몬스터가 생성됐어요.
spawn_view-saved-minutes = { $n ->
        [0] 밝기는 방금 세계를 저장했을 때의 것
       *[other] 밝기는 { $n }분 전에 세계를 저장했을 때의 것
    }
spawn_view-saved-hours = 밝기는 { $n }시간 전에 세계를 저장했을 때의 것
spawn_view-saved-days = 밝기는 { $n }일 전에 세계를 저장했을 때의 것
spawn_view-game-open = 게임이 열려 있어요: 5분마다 세계를 저장해요.
    .server = 서버가 실행 중이에요: 5분마다 세계를 저장해요.
spawn_view-unlit = [청크](term-chunk) { $n }개에서 밝기가 계산되지 않았어요: 그곳에는 아무것도 표시되지 않았어요. 누군가 가까이 가면 게임이 계산해요.
spawn_view-why = [여기가 표시되지 않은 이유](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = 몬스터: 항상
spawn_view-here-night = 몬스터: 밤에만
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = 레이어를 보려면 지도를 확대하세요.
spawn_view-fair-cut = 페어 플레이에서는 단면 없이만 레이어가 보여요. 단면이 있으면 플레이어가 아직 가 보지 않은 동굴이 드러나기 때문이에요.
