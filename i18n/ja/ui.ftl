ui-tag-beta = {" "}（ベータ）

ui-tag-alpha = {" "}（アルファ）

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names }ほか{ $rest }つ
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }、{ $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }、{ $n }、アップデート：{ $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = { $n }秒後に押せるようになります
ui-wait-ok = { $ok }（{ $n }）
ui-wait-early = あと{ $n }秒待ってください。ボタンの線がいっぱいになると押せます。
ui-waiting = 少し待ってください
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = Alt + 左矢印キーや、マウスの横の「戻る」ボタンでも戻れます。

ui-failed-start = うまくいきませんでした

ui-category-adventure = アドベンチャー

ui-category-cursed = ふしぎなもの

ui-category-decoration = かざり

ui-category-economy = お金

ui-category-equipment = そうび

ui-category-food = 食べ物

ui-category-game-mechanics = ゲームのしくみ

ui-category-library = ライブラリ

ui-category-magic = まほう

ui-category-management = 管理

ui-category-minigame = ミニゲーム

ui-category-mobs = Mob

ui-category-optimization = 動きを軽くする

ui-category-social = 交流

ui-category-storage = ものをしまう

ui-category-technology = 技術

ui-category-transportation = 移動

ui-category-utility = べんりツール

ui-category-worldgen = ワールド生成

ui-sides-both-optional = ゲームの中（サーバーは入れなくてもOK）

ui-sides-both = ゲームの中とサーバーの両方

ui-sides-client = ゲームの中だけ：[クライアント専用Mod](term-client-mod)

ui-sides-server = サーバーだけ：[サーバー専用Mod](term-server-mod)

ui-sides-client-plain = ゲームの中だけ

ui-sides-server-plain = サーバーだけ

ui-count-millions = { $whole }.{ $tenth }M

ui-count-thousands = { $n }K
ui-thousands = {","}

ui-size-gb = { $whole }.{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $month }月{ $day }日

ui-ago-now = たった今

ui-ago-minutes = { $n }分前

ui-ago-hours = { $n }時間前

ui-ago-days = { $n }日前

ui-files = { $n }個のファイル

ui-size-mb-tenths = { $whole }.{ $tenth } MB
ui-retry = もう一度
ui-details = くわしく
ui-copy = コピー

ui-wait-skip = もう待たない
    .tip = ボタンがすぐ押せるようになります。質問は出ます。待つようにもどすには「{ setup-title }」で。
