# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = 찾기: 아이템, 몹, 구조물, x z
# Over the list while nothing is typed.
world_find-tip = 찾을 것이나 장소를 입력해요: 120 −340
world_find-none = 찾은 것이 없어요
    .text = 다른 단어나 장소로 해 봐요: 120 −340
world_find-reading = 아직 세계를 읽는 중이에요: 나중에 더 찾을 수 있어요
# The first line when a place is typed.
world_find-go = x { $x }, z { $z }(으)로 이동
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } (청크 { $n }개)
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = 블록
world_find-blocks-all = 월드 전체
world_find-blocks-twin = ‘{ $name }’도 함께 찾아요
world_find-blocks-tip = 월드 전체에서 블록 찾기: 게임이 이미 만든 이 차원의 청크를 모두 읽고, 어디에 있는지 지도에 보여 줘요.
world_find-blocks-more = { $n }개 더: 더 정확한 단어를 입력하세요
world_find-blocks-fair = 페어 플레이에서는 월드 전체에서 블록을 찾지 않아요
    .tip = 페어 플레이는 플레이어가 직접 볼 수 있었던 것만 보여 줘요. 지도의 ‘페어 플레이’ 버튼으로 끌 수 있어요.

world_find-blocks-stop = { common-stop }
    .tip = 찾은 것은 지도에 남아요
world_find-blocks-tick = 선택하면 다른 것과 함께 찾아요({ $keys })
world_find-blocks-hint = — 체크하면({ $keys }) 여러 개를 한꺼번에 찾을 수 있어요
world_find-blocks-find = 선택한 것 찾기({ $n })
    .tip = 선택한 블록을 월드 전체에서 찾아요: 모든 장소를 가까운 순서로 한 목록에 보여 줘요
world_find-blocks-most = 한 번에 { $n }개까지만 찾을 수 있어요
world_find-said-block = { $name }, { $on ->
        [yes] 체크됨
       *[other] 체크 안 됨
    }. 선택: { $n }개

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = 표시 중: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] 가장 가까운 곳
        [place] 가장 가까운 곳
        [spawner] 가장 가까운 것
       *[other] 가장 가까운 것
    }
    .tip = { $player ->
        [yes] 플레이어에게 가장 가까워요
       *[other] 지도 가운데에 가장 가까워요
    }
world_find-back = 이전 장소
    .tip = { $player ->
        [yes] 플레이어에게서 조금 더 가까워요
       *[other] 조금 더 가까워요
    }
world_find-next = 다음 장소
    .tip = { $player ->
        [yes] 플레이어에게서 조금 더 멀어요
       *[other] 조금 더 멀어요
    }
world_find-at = { $k } / { $n }
world_find-said = { $what } — { $k } / { $n }
world_find-round = 가장 먼 곳이었어요. 다시 가장 가까운 곳이에요
    .back = 가장 가까운 곳이었어요. 이제 가장 먼 곳이에요
world_find-off = 그만 표시

## Structures: their sections by where they come from, their variants
world_find-source-game = 게임 구조물
# $name: a datapack's name (its folder or file).
world_find-source-pack = 데이터 팩 ‘{ $name }’
world_find-source-unknown = 모드나 데이터 팩을 찾을 수 없어요
    .tip = 이 구조물들은 지금은 게임 폴더에 없는 모드나 데이터 팩에서 세계에 남은 거예요.
# On hovering a structure whose name is made from its id.
world_find-from-id = 모드에 이 구조물의 이름이 없어서 파일 속 이름으로 만들었어요.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = 기본
world_find-variant-n = 변형 { $n }
world_find-variant-mountain = 산
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] 여름
        [winter] 겨울
        [autumn] 가을
       *[spring] 봄
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = 클릭하면 같은 종류를 지도에 모두 보여 줘요

world_find-things-reading = 월드의 상자를 읽는 중: { $n }%
world_find-things-full = 이 월드에는 아이템이 아주 많아서 전부 보이지는 않아요
world_find-sells = 판매: { $name }
world_find-buys = 구매: { $name }
world_find-from = { $many ->
        [one] 에메랄드 { $n }개
       *[other] 에메랄드 { $n }개부터
    }
world_find-xyz = x { $x }, z { $z }, 높이 { $y }
world_find-away = { $n }블록 거리
world_find-spot-n = { $n }개 · { $at }
world_find-spot-price = 에메랄드 { $n }개 · { $at }
world_find-then-mobs = 이어서 몹이 소지한 것 (가까운 순)
world_find-more-places = { $n }곳 더
world_find-more-kinds = 그 외 { $n }개: 낱말을 더 자세히 입력
world_find-ahead = 미리 보기
    .tip = 다음 주민이 팔 것: 월드 시드로 계산
world_find-ahead-line = { $work }, { $level }, { $n }번째 · { $price }

world_find-hidden = { $n }개 더 — 다른 모드
world_find-show-all = 모두 보기
world_find-at-tip = @와 모드 이름을 쓰면 그 모드 안에서만 찾아요
world_find-funnel = { suggest-title }
world_find-funnel-of = 모드 안에서만 찾기: { $name }
world_find-ticks = 모드 안에서만 찾기
    .text = 숫자: 그 모드에서 찾을 수 있는 수
world_find-only-mods = 이 모드만:
world_find-without-mods = 이 모드 빼고:
world_find-unfilter = 필터 없애기
world_find-unfilter-one = 필터 없애기: { $name }
world_find-no-mod = 이 세계에는 ‘{ $name }’ 모드가 없어요
world_find-mod-empty = 이 세계에는 ‘{ $name }’ 모드의 것이 없어요
