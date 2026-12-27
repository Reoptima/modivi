# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = 한 키에 겹친 동작과 나누는 방법.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "스페이스"); $first, $second: two of its actions, as the game names them.
keys-home = 키 { $n }개가 한 번에 여러 가지 일을 해요
    .text = 예를 들어 { $key }: ‘{ $first }’와(과) ‘{ $second }’. 게임에서 누르면 둘 다 일어나요.
    .button = 키 바꾸기

## The screen
keys-title = 키
keys-about = 키 하나에 동작이 여러 개 걸려 있는 곳을 볼 수 있어요. 게임에서 그런 키를 누르면 전부 한꺼번에 일어나요.
keys-reading = 게임 설정을 읽는 중…
keys-no-file = 게임에 아직 자기 설정이 없어요. 한 번 실행하면 여기에 키가 나타나요.
keys-all-good = 모든 키가 나뉘어 있어요
    .text = 두 동작이 겹친 키가 없어요.
# A caption over the cards. $n: how many keys.
keys-real = 서로 방해하는 키 · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = 한 번에 동작 { $n }개
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = 게임
# An action and whose it is, in a list.
keys-action-of = ‘{ $action }’({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = 마우스 { $n }번 버튼
keys-change-button = 다른 키
    .tip = 이 동작에 다른 키를 고르기
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = 같은 키지만 괜찮은 것 · { $n }
    .text = 일부러 그렇게 되어 있어요. 아무것도 바꿀 필요 없어요.
keys-calm-game = 게임 자체가 이렇게 되어 있어요. F3은 디버그 화면을 열고, 다른 키와 함께 누르면 훨씬 많은 일을 해요.
keys-calm-sometimes = 둘 중 하나는 크리에이티브 모드나 관전 모드에서만 작동해서 서로 거의 방해하지 않아요.
keys-calm-held = 도우미 키예요. 웅크리거나 달릴 때 손가락이 이미 놓여 있는 곳에 모드가 일부러 둔 거예요.
keys-calm-one-mod = 두 동작 모두 같은 모드 것이에요. 제작자가 그렇게 정했어요. 보통 하나는 메뉴에서, 다른 하나는 세계에서 작동해요.
keys-calm-gone = 하나는 지금 꺼져 있거나 빠진 모드 것이에요. 그 모드 없이 다음에 게임을 켜면 게임이 이 키를 알아서 잊어요.
# The names of the game's own menus, as the game shows them.
keys-where = 게임 안에서는 ‘설정...’ → ‘조작...’ → ‘키 지정...’이에요. 여기서 바꾼 것은 다음에 게임을 실행할 때 적용돼요.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "게임" or the mod's name).
keys-change = ‘{ $action }’의 새 키
    .of = ‘{ $action }’({ $whose })의 새 키
    .text = 키보드의 키를 눌러 주세요. 마우스 버튼도 돼요: 가운데 버튼이나 옆 버튼. Esc를 누르면 취소돼요.
keys-change-waiting = 키를 누르기를 기다리는 중…
keys-change-same = 지금과 같은 키예요.
keys-change-free = 이 키는 비어 있어요.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = 이미 쓰고 있어요: { $names }. 게임에서 누르면 전부 한꺼번에 일어나요.
keys-change-free-keys = 빈 키:
keys-change-keypad = 숫자 키패드에서 눌렀나요? 그럼 이걸 고르세요:
keys-change-ok = 정하기
keys-change-none = 키 없음
    .tip = 이 동작에서 키를 아예 빼요. ‘{ history-title }’에서 되돌릴 수 있어요.
