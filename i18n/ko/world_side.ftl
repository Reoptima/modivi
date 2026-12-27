# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = 이 세계에는 아직 땅이 없어요: 아직 아무도 플레이하지 않았어요.

## Players and marks
world_side-players = 플레이어
world_side-player-seen = 마지막으로 게임에 있었던 때: { $when }
world_side-more = 자세히
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = 지도에서 보기
world_side-player-things = 물건
    .tip = 플레이어가 입은 것, 지닌 것, 엔더 상자에 든 것
world_side-player-less = 접기
world_side-player-mode = { $mode ->
        [0] 서바이벌 모드
        [1] 크리에이티브 모드
        [2] 모험 모드
        [3] 관전 모드
       *[other] 게임 모드를 알 수 없음
    }
world_side-player-played = 이 세계에서: { $time }
world_side-player-went = 이동 거리: 걷기, 수영, 탈것, 비행으로 { $km }km
world_side-player-mined = 캔 블록: { $n }개, 그중 다이아몬드 광석: { $diamonds }개
world_side-player-fights = 물리친 몹: { $kills }, 죽은 횟수: { $deaths }
world_side-player-level = 경험치 레벨: { $n }
world_side-marks = 표시

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = 플레이어의 흔적
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = 열어 본 상자: 청크 { $n }개
    .text = 누군가 열어 본 상자와 통이에요. 소중한 것은 아니지만 여기에 플레이어가 왔었다는 흔적이에요. 게임은 상자를 닫힌 채로 놓거든요. ‘{ world_trim-opened }’가 체크되어 있으면 다듬기가 이것을 남겨요.

## The chunk clicked on the map
world_side-chunk = 청크 { $x }, { $z }
world_side-chunk-blocks = 블록 { $x0 }, { $z0 }부터 { $x1 }, { $z1 }까지
world_side-chunk-none = 여기에는 청크가 없어요: 게임이 아직 만들지 않았어요
world_side-chunk-later = 이곳은 아직 읽는 중이에요
world_side-chunk-spawners = 몬스터 생성기: { $n }
world_side-chunk-opened = 열어 본 상자나 통 — 플레이어의 흔적
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = ‘{ $colors }’ 색으로 지도 보기
world_side-chunk-copy = 좌표 복사
    .short = 복사
    .tip = 이 청크 가운데의 좌표(x와 z)예요. 어디에든 붙여 넣을 수 있어요 ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = 복사했어요: { $x } { $z }

## Structures
world_side-structures = 구조물

world_side-traders-chips = 직업을 고르면 그 상인들이 목록과 지도에 표시돼요
