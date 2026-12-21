# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = 안에 뭐가 있는지 보기
    .tip = 열 때 게임이 하는 것과 똑같이 Modivi가 전리품을 계산해요.
chest_loot-fair = 페어 플레이에서는 아직 열지 않은 보관함에 뭐가 있는지 Modivi가 알려 주지 않아요. 지도의 ‘페어 플레이’ 버튼으로 끌 수 있어요.
# Suspicious sand or gravel.
chest_loot-unbrushed = 아직 아무도 파내지 않았어요.

## What the game will put there
chest_loot-sealed = 아직 열지 않았어요. 열면 안에 이게 들어 있을 거예요.
chest_loot-brushed = 솔로 파내면 나오는 것:
chest_loot-hover = 열면 안에 들어 있을 것:
# Under a thing the game will put there.
chest_loot-coming = 열 때 여기에 들어가요.
# What a screen reader says of it: $what, the thing.
chest_loot-will = 들어갈 것: { $what }
chest_loot-nothing = 열어도 비어 있을 거예요.
# The title's tip: $id, a loot table's name.
chest_loot-table = 전리품 테이블: { $id }
chest_loot-anyone = 누가 열어도 같아요: 플레이어든, 호퍼든, 폭발이든.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = 행운 없이 계산했어요. 여는 사람에게 ‘행운’ 효과가 있으면 다르게 나와요.
chest_loot-code = 모드 { $mods }이(가) 여기에 자기 아이템을 넣을 수 있어요. 그 아이템은 여기 없고, 그러면 나머지는 다른 칸에 들어가요.
chest_loot-code-any = 다를 수 있어요: { $mods }은(는) 코드로 전리품을 바꾸는데, 어느 보관함인지는 파일로 알 수 없어요.
chest_loot-rule = 다를 수 있어요: 테이블에 Modivi가 모르는 모드 { $mods }의 규칙이 있어요.
# $tables, loot tables' names, $n of them.
chest_loot-old = 전리품 테이블 { $tables }은(는) 옛 버전용으로 쓰였어요. 게임은 규칙 일부를 건너뛰고, Modivi도 똑같이 계산해요.
chest_loot-items = 다를 수 있어요: 모드 아이템에 어떤 마법이 붙을지는 그 아이템의 속성에 달려 있는데, 그건 파일에 없어요.
chest_loot-map = 지도가 어디를 가리킬지는 열 때 게임이 정해요. 알맞은 곳이 없으면 지도는 없어요.
chest_loot-biome = 다를 수 있어요: 테이블이 생물 군계를 보는데, 이곳의 생물 군계를 읽을 수 없어요.
chest_loot-opener = 다를 수 있어요: 무엇이 나올지는 누가 여느냐에 달려 있어요.
chest_loot-world = 다를 수 있어요: 무엇이 나올지는 열 때의 세계(날씨, 시간, 구조물)에 달려 있어요.
chest_loot-odd = 다를 수 있어요: 테이블에 Modivi가 게임과 다르게 계산하는 규칙이 있어요.
chest_loot-lost = 아이템 { $n }개가 더 들어가지 않아요. 게임은 그것을 넣지 않아요.
chest_loot-loose = 게임이 이것을 어느 칸에 놓을지는 미리 알 수 없어요. 모드 보관함은 칸 수가 따로 있어요.

## What is not known
chest_loot-seed = 안에 뭐가 있을지 미리 알 수 없어요. 열 때 게임이 골라요.
chest_loot-seed-brushed = 안에 뭐가 있을지 미리 알 수 없어요. 파낼 때 게임이 골라요.
chest_loot-version = Minecraft { $version }에서는 Modivi가 아직 전리품을 미리 계산하지 못해요.
# $id, a loot table's name.
chest_loot-missing = 전리품 테이블 { $id }이(가) 게임에도 모드에도 없어요. 아마 비어 있을 거예요.
chest_loot-broken = 전리품 테이블 { $id }을(를) Modivi가 읽지 못했어요. 안에 뭐가 있는지 여기서는 알 수 없어요.
# $list, things' names.
chest_loot-could = 들어 있을 수 있는 것: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = 아직 열지 않은 보관함 { $n }개 더: 안에 뭐가 있는지 보기
# While what they hold is drawn.
chest_loot-find-drawing = 아직 열지 않은 보관함 { $n }개의 내용물을 계산하고 있어요…
# A place of what was found; $name, the container.
chest_loot-place = { $name }, 아직 열지 않음
chest_loot-place-brushed = 수상한 모래나 자갈, 아직 파내지 않음
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = 다를 수 있어요
