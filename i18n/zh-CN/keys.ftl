# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = 哪些按键上有多个操作，以及怎么分开。
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "空格"); $first, $second: two of its actions, as the game names them.
keys-home = 有 { $n } 个按键同时做好几件事
    .text = 比如 { $key }：“{ $first }”和“{ $second }”。在游戏里一按，两件事都会发生。
    .button = 改按键

## The screen
keys-title = 按键
keys-about = 这里能看到哪个按键上同时挂着好几个操作。在游戏里按下这样的键，所有操作会一起发生。
keys-reading = 正在读取游戏设置……
keys-no-file = 游戏还没有自己的设置。启动一次，这里就会出现它的按键。
keys-all-good = 所有按键都分开了
    .text = 没有哪个按键同时有两个操作。
# A caption over the cards. $n: how many keys.
keys-real = 互相干扰 · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = 同时 { $n } 个操作
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = 游戏
# An action and whose it is, in a list.
keys-action-of = “{ $action }”（{ $whose }）
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = 鼠标按键 { $n }
keys-change-button = 换个按键
    .tip = 给这个操作选另一个按键
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = 也在同一个按键上，但没关系 · { $n }
    .text = 这是故意的，什么都不用改。
keys-calm-game = 游戏本身就是这样设计的：F3 打开调试屏幕，和其他键一起按还能做很多事。
keys-calm-sometimes = 其中一个只在创造模式或旁观模式下起作用，所以它们很少互相干扰。
keys-calm-held = 这是辅助键：模组特意把它放在你潜行或疾跑时手指本来就按着的地方。
keys-calm-one-mod = 两个操作都来自同一个模组：作者就是这样设计的。通常一个在菜单里起作用，另一个在世界里起作用。
keys-calm-gone = 其中一个属于已关闭或已移除的模组。下次不带它启动时，游戏会自己忘掉这个按键。
# The names of the game's own menus, as the game shows them.
keys-where = 在游戏里是“选项…”→“按键控制…”→“按键绑定…”。你在这里改的，游戏下次启动时就会用上。

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "游戏" or the mod's name).
keys-change = 给“{ $action }”换新按键
    .of = 给“{ $action }”（{ $whose }）换新按键
    .text = 按下键盘上的一个键。鼠标按键也可以：中键或侧键。按 Esc 取消。
keys-change-waiting = 等你按下一个键……
keys-change-same = 这就是现在的按键。
keys-change-free = 这个按键是空的。
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = 这个按键已经被占用了：{ $names }。在游戏里一按，所有操作都会一起发生。
keys-change-free-keys = 空闲的按键：
keys-change-keypad = 按的是小键盘吗？那就选这个：
keys-change-ok = 设定
keys-change-none = 不设按键
    .tip = 把这个操作的按键完全去掉。可以在“{ history-title }”里恢复。
