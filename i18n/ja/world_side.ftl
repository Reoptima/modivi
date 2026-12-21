# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = このワールドにはまだ地形がありません：まだだれも遊んでいません。

## Players and marks
world_side-players = プレイヤー
world_side-player-seen = 最後にゲームにいたのは { $when }
world_side-more = くわしく
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = マップで見る
world_side-player-things = 持ち物
    .tip = プレイヤーの装備、持ち物、エンダーチェストの中身
world_side-player-less = 閉じる
world_side-player-mode = { $mode ->
        [0] サバイバルモード
        [1] クリエイティブモード
        [2] アドベンチャーモード
        [3] スペクテイターモード
       *[other] ゲームモードは不明
    }
world_side-player-played = このワールドで：{ $time }
world_side-player-went = 移動距離：歩き、泳ぎ、乗り物、飛行で { $km } km
world_side-player-mined = 掘ったブロック：{ $n }、そのうちダイヤモンド鉱石：{ $diamonds }
world_side-player-fights = 倒したMob：{ $kills }、死んだ回数：{ $deaths }
world_side-player-level = 経験値レベル：{ $n }
world_side-marks = 目印

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = プレイヤーの跡
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = 開けられたチェスト：{ $n }チャンク
    .text = 誰かが開けたチェストや樽です。大事なものではありませんが、プレイヤーがここに来た跡です。ゲームはチェストを閉じた状態で置きます。「開けたチェストを残す」にチェックがある間、刈り込みはこれを残します。

## The chunk clicked on the map
world_side-chunk = チャンク { $x }, { $z }
world_side-chunk-blocks = ブロック { $x0 }, { $z0 } から { $x1 }, { $z1 } まで
world_side-chunk-none = ここにチャンクはありません。ゲームがまだ作っていません
world_side-chunk-later = この場所はまだ読み込み中です
world_side-chunk-spawners = モンスタースポナー：{ $n }
world_side-chunk-opened = 開けられたチェストや樽 — プレイヤーの跡
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = マップの色を「{ $colors }」にする
world_side-chunk-copy = 座標をコピー
    .short = コピー
    .tip = このチャンクの真ん中の座標（x と z）です。どこにでも貼り付けられます（{ $keys }）。
# $x, $z: the coordinates copied.
world_side-chunk-copied = コピーしました：{ $x } { $z }

## Structures
world_side-structures = 構造物

world_side-traders-chips = 職業を選ぶと、その商人が一覧とマップに表示されます
