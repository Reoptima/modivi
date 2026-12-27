# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = 최적화 모드, 컴퓨터에 맞는 렌더 거리, 게임 메모리.
speed-home = 게임이 느린가요? 어떤 모드가 빠르게 해 주는지, 무엇을 바꾸면 되는지 알려 줄게요.
    .button = 게임 빠르게 하기

## The screen
speed-title = 게임이 느린가요?
speed-about = 게임을 더 빠르게 하는 것: 최적화 모드, 방해하는 것, 세계를 얼마나 멀리까지 그리는지, 그리고 게임이 쓸 수 있는 메모리.

speed-trouble = 방해하는 것
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine과 { $with }은(는) 함께 작동하지 않아요. 게임이 실행되지 않거나 더 느려질 수 있어요. { $with }을(를) 남기는 게 좋아요.
    .button = OptiFine 끄기
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first }와(과) { $second }은(는) 같은 일을 해서 서로 방해해요. 하나면 충분해요.
    .button = { $second } 끄기
# $name: the shader pack.
speed-shaders = 셰이더 ‘{ $name }’이(가) 켜져 있어요. 예쁘지만 그래픽 카드에 가장 무거워요. 게임이 느리면 꺼 보세요.
    .button = 셰이더 끄기

speed-mods = 최적화 모드
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] 잘 알려진 모드만 있어요.
       *[other] 수백만 명이 쓰는 잘 알려진 모드만 있어요.
    } { $game }용이 있는지 Modrinth에서 확인했어요.
speed-asking = { $game }용으로 무엇이 있는지 Modrinth에서 보는 중…
speed-no-loader = 모드는 모드 로더(Fabric, NeoForge 등)와 함께 설치해요. 이 게임 버전에는 없어요.
speed-offline = 안 됐어요: Modrinth에 물어볼 수 없었어요. 인터넷을 확인해 주세요.
    .button = 다시 시도
speed-all-set = 속도에 중요한 건 이미 다 있어요.
# $names: the mods for speed that are here.
speed-already = 이미 있어요: { $names }
speed-install = 설치
    .tip = 필요한 것과 함께 Modrinth에서 내려받아요. ‘{ history-title }’에서 뺄 수 있어요.
speed-turn-on = 켜기
    .tip = 이미 있는데 꺼져 있을 뿐이에요. 켤게요.
# $n: how many mods.
speed-install-all = 모두 설치: { $n }
    .tip = 필요한 것과 함께 Modrinth에서 내려받아요. ‘{ history-title }’의 버튼 하나로 전부 되돌릴 수 있어요.

# What each mod does.
speed-mod-sodium = 세계를 훨씬 빠르게 그려요. 보통 초당 프레임이 가장 많이 올라가요.
speed-mod-embeddium = 세계를 훨씬 빠르게 그려요. Forge와 NeoForge용 Sodium이에요.
speed-mod-lithium = 세계 자체를 빠르게 해요: 몹, 장치, 물리. 게임 내용은 바뀌지 않아요.
speed-mod-canary = 세계 자체를 빠르게 해요: 몹, 장치, 물리. Forge용 Lithium이에요.
speed-mod-ferritecore = 게임에 필요한 메모리가 줄어요.
speed-mod-modernfix = 게임이 더 빨리 켜지고 메모리도 덜 써요.
speed-mod-immediatelyfast = 화면과 메뉴의 글자, 아이콘, 아이템을 더 빠르게 그려요.
speed-mod-entityculling = 벽 뒤에 숨어 안 보이는 몹과 상자는 그리지 않아요.
speed-mod-moreculling = 어차피 안 보이는 블록 면은 그리지 않아요. 예를 들어 나뭇잎 안쪽.
speed-mod-dynamicfps = 게임을 최소화하거나 다른 창에 있을 때 컴퓨터에 거의 부담을 주지 않아요.
speed-mod-badoptimizations = 하늘, 빛, 손에 든 지도 같은 쓸데없는 계산을 줄여요.
speed-mod-c2me = 세계의 새로운 곳을 더 빨리 만들고 불러와요.
speed-mod-scalablelux = 빛을 더 빨리 계산해서 세계가 더 빨리 불러와져요.
speed-mod-slipstream = 다 그린 화면을 Mac 화면에 더 빨리 보여 줘요.
speed-mod-gla = Apple의 오래된 OpenGL 4.1 대신 OpenGL 4.6을 게임에 줘요. 복잡한 셰이더와 Voxy 같은 모드에 필요해요. 코드 일부는 공개되어 있지 않아요.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = 렌더 거리
# $render, $sim: chunks now.
speed-distance-now = 지금: 렌더 거리 청크 { $render }개, 시뮬레이션 거리 청크 { $sim }개
speed-distance-about = 렌더 거리는 세계가 얼마나 멀리까지 보이는지예요. 시뮬레이션 거리는 주변 세계가 얼마나 멀리까지 살아 움직이는지예요: 식물이 자라고 몹이 다녀요. 작을수록 컴퓨터가 편해요.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = 이 컴퓨터의 메모리는 { $gb } GB예요. 렌더 거리 { $render }, 시뮬레이션 거리 { $sim }이면 무리가 없어요.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] 렌더 거리는 이미 더 짧아서 Modivi가 늘리지 않아요.
       *[sim] 시뮬레이션 거리는 이미 더 짧아서 Modivi가 늘리지 않아요.
    }
speed-distance-ok = 메모리 { $gb } GB인 컴퓨터에 딱 맞아요.
speed-distance-set = { $render }, { $sim }(으)로 바꾸기
    .tip = 안개가 가까워지지만 게임은 빨라져요. ‘{ history-title }’에서 되돌릴 수 있어요.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = 메모리가 부족하면 게임이 뚝뚝 끊기거나 튕겨요. 그럴 때는 늘려 주세요. 충분하다면 더 늘려도 빨라지지 않아요. { setup-memory-hint }
speed-no-file = 게임에 아직 자기 설정이 없어요. 한 번 실행하면 여기서 거리를 바꿀 수 있어요.
speed-next-start = 바꾼 것은 다음에 게임을 실행할 때 적용돼요. 무엇이든 ‘{ history-title }’에서 되돌릴 수 있어요.
