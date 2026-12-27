# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = 마우스로 지도를 끌고, 휠로 가까이 또는 멀리 볼 수 있어요. 장소를 클릭하면 거기에 무엇이 있는지 보여 줘요.
# The scale's line: $n blocks.
world_map-scale = { $n }블록

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = 레이어
    .tip = 지도의 색과 지도에 표시할 것
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = 페어 플레이
    .on = 서바이벌처럼 보는 지도: 플레이어가 볼 수 있었던 땅과 가까이 간 구조물만 보여요. 나머지는 안개에 가려지고, 지하와 생성기는 안 보이며, 단면은 네더에서만 돼요. 누르면 모두 보여요.
    .off = 지도를 서바이벌처럼 보기: 플레이어가 못 본 곳은 안개로 가리고, 지하, 생성기, 가까이 가지 않은 구조물도 숨겨요.
# Under the pointer, over land in fair play's fog.
world_map-fog = 안개 속: 플레이어가 여기까지는 못 봤어요
world_map-bare-back = 지도 위의 것 다시 보이기 (F1 또는 Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = 이동 버튼
    .tip = 화살표, 회전, 위아래, 가까이·멀리를 버튼으로 해요. 마우스나 키가 불편한 사람을 위한 거예요. 마우스와 키는 버튼 없이도 돼요.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = 도움말
    .tip = 아래 도움말 보이기 또는 숨기기
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = 목록
    .tip = 플레이어, 표시, 구조물, 소중한 것, 플레이어의 흔적
# For a screen reader: the map's name, and what is said after it.
world_map-map = 세계 지도
    .tip = 방향키로 지도를 움직이고, 플러스와 마이너스로 가까이 또는 멀리 봐요. Home은 플레이어에게 가요. M은 3D 보기를 열어요. 지도에 있는 건 모두 ‘{ world_map-lists }’에도 있어요.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = 이 세계에는 저장된 땅이 없어요. 지도에 보여 줄 게 없어요.
    .old = 이 세계의 땅은 아주 오래된 게임 버전(1.2 이전)의 형식으로 저장돼 있어요. Modivi는 이 형식을 그리지 못해요.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = 플레이어에게 (Home)
    .none = 이 차원에는 플레이어가 없어요
world_map-whole = 세계 전체
world_map-nearer = 가까이 (+)
world_map-farther = 멀리 (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = 지도를 왼쪽으로 옮기기 (왼쪽 방향키)
world_map-up = 지도를 위로 옮기기 (위쪽 방향키)
world_map-down = 지도를 아래로 옮기기 (아래쪽 방향키)
world_map-right = 지도를 오른쪽으로 옮기기 (오른쪽 방향키)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = 높이
world_map-height-top = 지표
    .tip = 하늘에서 보듯 위에서 본 땅이에요.
world_map-height-whole = 전체
    .tip = 네더 전체를 자르지 않고 보여 줘요.
world_map-height-slice = 단면
    .tip = 이 높이 아래에 있는 것이 보여요. 동굴에서 Xaero 미니맵이 보여 주는 것과 같아요.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D 보기 (M): 고른 청크 주변 지역 (시험판)
    .back = 지도로 돌아가기 (M 또는 Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = 세계 일부의 3D 보기
    .tip = 방향키와 W A S D로 움직이고, Q와 E로 돌리고, R과 F로 기울이고, 플러스와 마이너스로 가까이 또는 멀리 봐요. C는 확대해서 보고, M이나 Esc는 지도로 돌아가요.
# Along the view's bottom.
world_map-3d-hint = 끌면 움직이고, 오른쪽 버튼으로 끌면 돌아가고, 휠로 가까이 또는 멀리 볼 수 있어요. C로 확대해서 보고, M으로 지도로 돌아가요.
world_map-3d-making = 지역을 만드는 중…
world_map-3d-empty = 여기에는 저장된 땅이 없어요. 보여 줄 것이 없어요.
world_map-3d-unsupported = 이 컴퓨터의 그래픽 카드로는 3D 보기를 할 수 없어요.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = { $n } × { $n } 청크 지역 보기
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = 왼쪽으로 돌리기 (Q)
world_map-3d-right = 오른쪽으로 돌리기 (E)
world_map-3d-up = 위에서 보기 (R)
world_map-3d-down = 옆에서 보기 (F)
world_map-3d-move-left = 왼쪽으로 이동 (왼쪽 방향키 또는 A)
world_map-3d-move-ahead = 앞으로 이동 (위쪽 방향키 또는 W)
world_map-3d-move-back = 뒤로 이동 (아래쪽 방향키 또는 S)
world_map-3d-move-right = 오른쪽으로 이동 (오른쪽 방향키 또는 D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = 거리
    .tip = 주변 땅이 각 방향으로 약 { $n }블록까지 보여요. 가까울수록 그래픽 카드가 편해요.
world_map-3d-reach-near = 가까이
world_map-3d-reach-middle = 중간
world_map-3d-reach-far = 멀리
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = 궤도
    .tip = 카메라가 바라보는 지점 주위를 돌아요
world_map-3d-fly = 비행
    .tip = 게임 속 관전자처럼 직접 날아요: W A S D, 스페이스는 위로, Shift는 아래로
# A tick while flying: off, one walks.
world_map-3d-through = 블록 통과
    .tip = 체크를 끄거나 N을 누르면 크리에이티브처럼 날아요: 벽은 막히고, 스페이스 두 번이면 내려오거나 날아올라요.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D 보기
    .tip = 하늘과 시간대, 아름다운 그래픽, 표시할 것, 품질.
world_map-3d-sky = 하늘
world_map-3d-show = 표시
world_map-3d-quality = 품질
world_map-3d-own = 직접 설정
world_map-3d-parts = 범위와 거리
world_map-3d-light-fancy = 아름다운 그래픽에서는 빛이 항상 켜져 있어요.
world_map-3d-hour-strip = 해를 끌어 시간대를 정해요. 방향키는 15분씩 움직여요.
world_map-3d-saving = 절약
    .tip = 메모리와 그래픽 카드의 일을 줄여요: 8 × 8 범위, 가까운 땅만.
world_map-3d-usual = 보통
    .tip = 16 × 16 범위, 먼 땅 전체, 그중 가까운 부분은 블록으로.
world_map-3d-full = 최고
    .tip = ‘보통’과 같고, 블록으로 된 땅이 훨씬 멀리 보여요.
world_map-3d-size = 구역
world_map-3d-fine = 먼 땅
    .tip = 주변 { $n }블록까지 질감과 나무가 있는 실제 블록(0은 색과 높이만)
world_map-3d-fine-plain = 단순
world_map-3d-fine-blocks = 블록
world_map-3d-fine-all = 블록, 더 멀리
world_map-3d-things = 몹과 아이템
    .tip = 동물, 몬스터, 주민, 갑옷 거치대, 액자, 그림, 땅에 떨어진 아이템을 게임이 저장한 자리에 보여 줘요.
world_map-3d-roof = 네더 천장
    .tip = 네더 전체를 덮는 기반암 층과 그 위에 있는 것들이에요. 천장이 없으면 위에서 아래 동굴이 보여요.
world_map-3d-thing-baby = 새끼
world_map-3d-thing-tame = 길들여짐
world_map-3d-thing-health = 체력: { $n }
world_map-3d-thing-wears = 착용: { $list }
world_map-3d-thing-inside = 내용물: { $list }
world_map-3d-hour = 시간대
    .tip = 이 화면에서만 바뀌고, 세계에는 아무 변화도 없어요.
world_map-3d-hour-plain = 항상 밝게
world_map-3d-hour-world = 세계와 같게
world_map-3d-hour-dawn = 해돋이
world_map-3d-hour-noon = 낮
world_map-3d-hour-dusk = 해넘이
world_map-3d-hour-night = 밤
world_map-3d-fancy = 아름다운 그래픽
    .tip = 햇빛 그림자, 부드러운 빛, 파도와 반사, 구름, 날씨. 그래픽 카드가 훨씬 많이 일하고 Modivi가 메모리를 더 써요.
world_map-3d-fancy-none = 이 컴퓨터의 그래픽 카드는 아름다운 그래픽을 보여 줄 수 없어요.
world_map-3d-weather-clear = 맑음
world_map-3d-weather-cloudy = 흐림
world_map-3d-weather-rain = 비
world_map-3d-weather-snow = 눈
world_map-3d-shoot = 버튼 없는 화면을 다운로드 폴더에 저장 (F2)
world_map-3d-light = 게임과 같은 빛
    .tip = 횃불, 용암, 창문이 세계에 저장된 대로 빛나요. 동굴이 완전히 어두워지지는 않아요.
world_map-3d-moving = 물, 불, 나뭇잎, 풀이 움직여요
    .tip = 켜 두면 그래픽 카드가 계속 일해요.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = 클릭하면 안을 볼 수 있어요
world_map-3d-chest-right = 오른쪽 클릭하면 안을 볼 수 있어요
world_map-3d-chest-player-click = 클릭하면 가진 것을 볼 수 있어요
world_map-3d-chest-player-right = 오른쪽 클릭하면 가진 것을 볼 수 있어요
world_map-3d-chest-none = 읽지 못했어요. 여기에는 열 것이 없어요.
world_map-3d-chest-player = 플레이어
world_map-3d-chest-worn = 착용
world_map-3d-chest-hand = 다른 손
world_map-3d-chest-carried = 보관함
world_map-3d-chest-ender = 엔더 상자
world_map-3d-chest-ender-of = 엔더 상자: { $who }
world_map-3d-chest-more = 손과 나머지
world_map-3d-chest-taken = { $all }칸 중 { $n }칸 사용
world_map-3d-chest-hint = 모서리의 작은 칸은 안에 무언가 들어 있다는 표시예요. 클릭하면 열리고, Esc를 누르면 돌아가요.
world_map-3d-chest-free = { $name }: 비어 있음
world_map-3d-chest-look = { $name } (겉모습용)
world_map-3d-chest-place = { $place ->
    [head] 머리
    [chest] 몸통
    [legs] 다리
    [feet] 발
   *[hand] 다른 손
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = 내구도: { $left } / { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n }블록
world_map-3d-north = 북쪽 보기
world_map-3d-surface = 지표로
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, { $way ->
        [north] 북쪽
        [east] 동쪽
        [south] 남쪽
       *[west] 서쪽
    }을 보는 중
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, { $way ->
        [north] 북쪽
        [east] 동쪽
        [south] 남쪽
       *[west] 서쪽
    }을 보는 중, 초당 { $speed }블록
# Buttons while flying.
world_map-3d-rise = 위로 (스페이스)
world_map-3d-sink = 아래로 (Shift)
world_map-3d-faster = 더 빠르게 (플러스 또는 휠)
world_map-3d-slower = 더 느리게 (마이너스 또는 휠)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    화면을 클릭하면 마우스로 둘러봐요. Esc로 풀어요. W A S D로 날고, 스페이스와 Shift로 오르내리고, Ctrl로 더 빠르게, 휠로 속도를 바꿔요. C로 확대해서 보고, M으로 지도로 돌아가요. { $mode ->
        [through] N을 누르면 크리에이티브처럼 블록 사이로 날아요.
       *[soars] 스페이스 두 번이면 걷고, N이면 블록을 통과해요.
    }
world_map-3d-walk-hint = 화면을 클릭하면 마우스로 둘러봐요. Esc로 풀어요. W A S D로 걷고, 스페이스로 점프, Ctrl로 달리기, Shift로 웅크리기. C로 확대해서 보고, M으로 지도로 돌아가요. 스페이스 두 번이면 날고, N이면 블록을 통과해요.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = 다 자람
world_map-3d-grown = { $n }% 자람
world_map-3d-power = 신호: 15 중 { $n }
world_map-3d-honey = 꿀: { $all } 중 { $n }
world_map-3d-zoom = 확대해서 보기(C 길게, 휠로 조절)
world_map-3d-gate-none = 이 차원문이 이어지는 곳에는 아직 아무도 간 적이 없어요: { $place }
world_map-3d-gate-click = 클릭하면 차원문을 지나가요
world_map-3d-gate-right = 날아 들어가거나 오른쪽 클릭하면 차원문을 지나가요
world_map-3d-live = 세계가 게임에서 열려 있어요. 게임이 저장할 때마다 화면이 바뀌어요.
    .server = 서버가 실행 중이에요. 서버가 세계를 저장할 때마다 화면이 바뀌어요.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who }님의 리스폰 지점이에요
world_map-3d-respawn-someone = 누군가의 리스폰 지점이에요 (플레이어 이름은 알 수 없어요)
world_map-3d-loot = 아직 아무도 열지 않았어요: 열 때 게임이 전리품을 넣어요.
world_map-3d-empty-inside = 안이 비어 있어요
world_map-3d-more = …외 { $n }개
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks }청크, 면 { $faces }개, 텍스처 { $pictures }개, 그래픽 카드에서 { $size }, { $ms }ms 만에 만듦

world_map-3d-trader-right = 오른쪽 클릭하면 거래를 볼 수 있어요
