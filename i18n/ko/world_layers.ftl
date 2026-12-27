# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = 지도 색
world_layers-colors-blocks = 블록
    .tip = 위에서 본 세계예요. 풀, 물, 모래, 눈.
world_layers-colors-time = 플레이어가 있던 곳
    .tip = 색이 따뜻할수록 플레이어가 오래 있던 곳이에요. 회색인 곳에는 아무도 머물지 않았어요.
world_layers-colors-age = 플레이어가 마지막으로 있던 때
    .tip = 플레이어가 있던 곳만 보여요. 밝을수록 최근, 어두울수록 오래전이에요(게임이 그곳을 마지막으로 저장한 날 기준). 아무도 머물지 않은 곳은 회색이에요.
world_layers-colors-size = 디스크 공간
    .tip = 각 청크가 디스크를 얼마나 차지하는지예요. 가장 밝은 곳이 가장 무거워요.
world_layers-colors-edges = 덜 만든 가장자리
    .tip = 주황색 청크는 게임이 만들기 시작만 한 곳이에요. 누가 지나간 세계의 가장자리에 있어요. 지워도 잃는 것이 없어요. 누가 오면 게임이 마저 만들어요.
world_layers-colors-biome = 생물 군계
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = 지도에 보이기
world_layers-layer-marks = 플레이어
world_layers-layer-more-marks = 침대, 죽은 곳, 표시
world_layers-layer-opened = 열어 본 상자
    .tip = 플레이어가 열어서 비운 상자와 통이에요. 여기 왔었다는 흔적이에요. 오른쪽 숫자는 그것이 있는 청크 수예요.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = 높이 Y { $y }에 있는 것만 보여요
world_layers-layer-deep = 지하 구조물
    .tip = 폐광, 고대 도시, 요새 같은 땅 밑의 구조물이에요. 점선으로 보여요. 단면에서는 이것과 상관없이 그 높이에 있는 구조물만 보여요.
world_layers-layer-spawners = 몬스터 생성기
    .tip = 어두운 우리: 몬스터가 나오는 곳이에요. 지도를 가까이 하면 보여요.
world_layers-layer-finds = { world-finds }
world_layers-more = 더 보기
    .tip = 덜 쓰는 것: 열어 본 상자, 지하 구조물, 몬스터 생성기.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = 페어 플레이에서 숨김
# The game's keys, as switches under «Ещё».
world_layers-f3 = 포인터 옆 자세히 (F3)
    .tip = 게임의 디버그 화면(F3)처럼 포인터 위치의 블록 좌표, 청크, 리전 파일, 생물 군계를 보여 줘요.
world_layers-borders = 청크 경계 (F3+G)
    .tip = 게임의 F3+G처럼 어떤 배율에서도 청크 격자와 리전 테두리를 보여 줘요.
world_layers-in-chunks = 오른쪽 숫자는 그것이 있는 청크 수예요.
world_layers-closer = 보려면 지도를 가까이 하세요
world_layers-legend-little = 조금
world_layers-legend-much = 오래
world_layers-legend-nobody = 아무도 머물지 않은 곳
world_layers-age-nobody = 여기에는 아직 아무도 머문 적이 없어요.
world_layers-legend-edge = 덜 만든 청크
world_layers-recent =
    { $days ->
        [7] 지난 1주 동안 누가 있던 곳만
        [30] 지난 1개월 동안 누가 있던 곳만
        [90] 지난 3개월 동안 누가 있던 곳만
        [180] 지난 반년 동안 누가 있던 곳만
        [365] 지난 1년 동안 누가 있던 곳만
       *[all] 누가 있던 모든 곳
    }
    .tip = 왼쪽으로 옮기면 최근에 간 곳만 보여요. 나머지는 회색이 돼요.
world_layers-biome-line = { $name }: 청크 { $n }개
world_layers-biome-more = 그 밖에 생물 군계 { $n }개
world_layers-biome-less = 줄여 보기
world_layers-picture = 지도를 이미지로 저장 (F2)
    .tip = 이 차원의 지도 전체를 지금 고른 색으로 ‘다운로드’에 이미지로 저장해요.
world_layers-picture-saving = 이미지를 저장하는 중…
world_layers-picture-saved = 이미지는 ‘다운로드’에 있어요: { $file }
world_layers-picture-none = 아직 저장할 것이 없어요.
world_layers-picture-failed = 이미지를 저장하지 못했어요: { $error }
world_layers-bare = 지도 위의 것 모두 숨기기 (F1)
    .tip = 게임의 F1처럼 지도 위의 것이 모두 숨겨지고 지도만 남아요. 되돌리려면 F1, Esc 또는 지도 구석의 버튼을 눌러요.

## Under the pointer
world_layers-spawner = 몬스터 생성기, 높이 { $y }
world_layers-group = { $name } 외 구조물 { $n }개
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = 그 밖: { $n }
world_layers-group-zoom = 클릭하면 지도가 가까워지고 하나하나 아이콘이 따로 나와요

world_layers-layer-traders = { world_things-group-traders }
    .tip = 거래하는 주민과 떠돌이 상인. 아이콘을 클릭하면 거래를 볼 수 있어요.
world_layers-layer-pets = 이름 있는 몹과 반려동물
    .tip = 이름표를 단 몹과 길들인 몹
