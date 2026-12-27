# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = 세계를 읽는 중…
world-reading-n = 세계를 읽는 중: { $all }개 중 { $done }개
world-head-land = 세계의 땅이 차지하는 크기: { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = 서버의 세계, 보기 전용. 땅이 차지하는 크기: { $size }
world-open-folder = 세계 폴더 열기
world-tab-map = 지도
# The tab's tip in a server's world.
world-map-about = 위에서 본 세계 지도와 3D 보기: 구조물, 플레이어, 침대, 스폰 지점을 볼 수 있어요.
world-tab-advancements = 발전 과제
world-advancements-about = 이 세계에서 이미 달성한 것과 남은 것. 게임 자체와 모드의 발전 과제를 플레이어마다 볼 수 있어요.
world-tab-trim = 다듬기
world-tab-copies = 사본
world-copies-about = 사본이 있으면 세계를 예전 모습으로 되돌릴 수 있어요. 게임 안에서나 백업 모드로 만든 사본도 여기에 나와요.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = 오버월드
world-dim-nether = 네더
world-dim-end = 엔드

## The map's side: colours and height
world-legend-today = 오늘

## Players and marks
world-player-unknown = 이름 없는 플레이어
world-mark-player = { $name }
world-mark-respawn = 침대 또는 리스폰 정박기: { $name }
world-mark-death = 마지막으로 죽은 곳: { $name }
world-mark-spawn = 세계의 스폰 지점
world-mark-waypoint = 웨이포인트 ‘{ $name }’
world-mark-xaero-death = Xaero 웨이포인트: 죽은 곳

## What does not appear in a world by itself
world-finds = 소중한 것
    .text = 세계에 저절로는 절대 생기지 않는 것들이에요. 게임이 구조물에 직접 놓는 상자와 블록은 빼요. 다시 생기니까요. 다듬기는 이런 곳을 건드리지 않아요.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = 신호기
    .line = 신호기
world-find-diamond = 다이아몬드 블록
    .line = 다이아몬드 블록
world-find-netherite = 네더라이트 블록
    .line = 네더라이트 블록
world-find-shulker = 셜커 상자
    .line = 셜커 상자
world-find-items = 안에 물건이 든 상자나 통
    .line = 안에 물건이 든 상자나 통
world-find-portal = 네더 차원문
    .line = 네더 차원문
world-find-opened = 열어 본 상자나 통
    .line = 열어 본 상자나 통

## Under the pointer
world-here-nobody = 여기에는 플레이어가 오지 않았어요
world-here-time = 플레이어가 여기 있었던 시간: { $time }
world-here-unreadable = 이 청크는 읽지 못했어요: 건드리지 않아요
world-here-saved = 마지막으로 온 때: { $when }
world-here-size = 이 청크의 크기: { $size }
world-here-size-big = 이 청크의 크기: 1MB 이상 (따로 .mcc 파일에 저장됨)
world-here-edge = 덜 만든 청크: 게임이 만들기 시작만 했어요
world-minutes = { $n }분
world-hours = { $n }시간

## Structures
world-structure = { $kind ->
        [village] 마을
        [mineshaft] 폐광
        [stronghold] 요새
        [fortress] 네더 요새
        [bastion] 보루 잔해
        [end_city] 엔드 도시
        [mansion] 삼림 대저택
        [monument] 바다 유적
        [temple] 사원
        [hut] 마녀의 오두막
        [igloo] 이글루
        [shipwreck] 난파선
        [ruins] 바다 폐허
        [trail_ruins] 옛길의 폐허
        [outpost] 약탈자 전초기지
        [ancient_city] 고대 도시
        [trial_chambers] 시련의 회당
        [portal] 폐허가 된 차원문
        [treasure] 땅에 묻힌 보물
        [fossil] 네더 화석
        [camp] 버려진 야영지
       *[other] 구조물
    }
world-structure-mod = { $name } ({ $mod_name })
