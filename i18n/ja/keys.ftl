# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = ひとつのキーに重なった操作と、その分け方。
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "スペース"); $first, $second: two of its actions, as the game names them.
keys-home = { $n }個のキーが一度にいくつもの動作をします
    .text = たとえば { $key }：「{ $first }」と「{ $second }」。ゲームで押すと両方が起きます。
    .button = キーを変える

## The screen
keys-title = キー
keys-about = 1つのキーにいくつもの動作が割り当てられている所がわかります。ゲームでそのキーを押すと、全部が一度に起きます。
keys-reading = ゲームの設定を読んでいます…
keys-no-file = ゲームにはまだ自分の設定がありません。一度起動すると、ここにキーが出てきます。
keys-all-good = すべてのキーが分かれています
    .text = ふたつの操作が重なっているキーはありません。
# A caption over the cards. $n: how many keys.
keys-real = ぶつかっているキー · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = 一度に{ $n }つの動作
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = ゲーム
# An action and whose it is, in a list.
keys-action-of = 「{ $action }」（{ $whose }）
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = マウスボタン{ $n }
keys-change-button = 別のキー
    .tip = この動作に別のキーを選ぶ
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = 同じキーでも問題ないもの · { $n }
    .text = わざとそうなっています。何も変えなくて大丈夫です。
keys-calm-game = ゲーム自体がこう作られています：F3はデバッグ画面を開き、ほかのキーと一緒に押すといろいろなことができます。
keys-calm-sometimes = 片方はクリエイティブモードかスペクテイターモードでしか働かないので、ほとんどぶつかりません。
keys-calm-held = 補助のキーです：スニークやダッシュのときに指がもともと置いてある所に、Modがわざと置いています。
keys-calm-one-mod = どちらも同じModの動作です：作者がそう決めました。たいてい片方はメニューで、もう片方はワールドの中で働きます。
keys-calm-gone = 片方は、いまオフになっているか外されたModのものです。そのModなしで次にゲームを起動すると、ゲームがこのキーを自分で忘れます。
# The names of the game's own menus, as the game shows them.
keys-where = ゲームの中では「設定…」→「操作設定…」→「キー割り当て…」です。ここで変えたことは、次にゲームを起動したときに反映されます。

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "ゲーム" or the mod's name).
keys-change = 「{ $action }」の新しいキー
    .of = 「{ $action }」（{ $whose }）の新しいキー
    .text = キーボードのキーを押してください。マウスのボタンでも大丈夫です：真ん中か横のボタン。Escでやめます。
keys-change-waiting = キーが押されるのを待っています…
keys-change-same = 今と同じキーです。
keys-change-free = このキーは空いています。
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = もう使われています：{ $names }。ゲームで押すと、全部が一度に起きます。
keys-change-free-keys = 空いているキー：
keys-change-keypad = テンキーで押しましたか？それならこちら：
keys-change-ok = 決める
keys-change-none = キーなし
    .tip = この動作からキーを外します。「{ history-title }」で元に戻せます。
