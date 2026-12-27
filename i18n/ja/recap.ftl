# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = ワールドのまとめ
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }、{ $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }、{ $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $year }年{ $from }〜{ $to }
       *[no] { $since }年{ $from }〜{ $year }年{ $to }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $mods ->
        [yes] 個の進捗を達成（Mod含む）
       *[no] 個の進捗を達成
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] ワールドにいた時間（分）
           *[hours] ワールドにいた時間
        }
        [way] 移動した距離
        [foot] 徒歩
        [swum] 泳ぎ
        [elytra] エリトラ
        [horse] ウマ
        [boat] ボート
        [rail] トロッコ
        [mined] 掘ったブロック
        [diamonds] 掘ったダイヤモンド鉱石
        [mobs] 倒したMob
        [deaths] 死んだ回数
        [jumps] ジャンプした回数
        [bred] 繁殖させた動物
        [fish] 釣った魚
        [trades] 村人との取引
       *[slept] ベッドで寝た回数
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] 分プレイ
           *[hours] 時間プレイ
        }
        [way] { $unit ->
            [km] km移動
           *[m] m移動
        }
        [foot] { $unit ->
            [km] km歩いた
           *[m] m歩いた
        }
        [swum] { $unit ->
            [km] km泳いだ
           *[m] m泳いだ
        }
        [elytra] { $unit ->
            [km] kmエリトラで飛行
           *[m] mエリトラで飛行
        }
        [horse] { $unit ->
            [km] kmウマで移動
           *[m] mウマで移動
        }
        [boat] { $unit ->
            [km] kmボートで移動
           *[m] mボートで移動
        }
        [rail] { $unit ->
            [km] kmトロッコで移動
           *[m] mトロッコで移動
        }
        [mined] 個のブロックを採掘
        [diamonds] 個のダイヤモンド鉱石
        [mobs] 体のMobを倒した
        [deaths] 回死亡
        [jumps] 回ジャンプ
        [bred] 匹の動物を繁殖
        [fish] 匹の魚を釣った
        [trades] 回、村人と取引
       *[slept] 回ベッドで寝た
    }

## The window: what is on the picture

recap-numbers = 数字
recap-numbers-none = ゲームはまだこのプレイヤーの記録を数えていません。ワールドで何分か遊ぶと数字が出ます。
recap-feats-none = このプレイヤーはまだ進捗を達成していません。
# Over the list. $most: no more find room on the picture.
recap-picked = { $most }個中{ $n }個を選択
recap-picked-all = { $most }個中{ $most }個を選択。これ以上は入りません。
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = 背景
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] 家
        [start] スポーン地点
        [loved] お気に入りの場所
        [last] 最後の場所
       *[map] マップ
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] あなたのベッドのそば
           *[no] プレイヤーのベッドのそば
        }
        [start] ワールドが始まる場所
        [last] { $you ->
            [yes] ワールドを出た場所
           *[no] プレイヤーがワールドを出た場所
        }
        [map-home] 上から、家のまわり
       *[map] 上から
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] いちばん長くいた場所
       *[no] みんなが長く過ごした場所
    }
recap-own = 自分で選ぶ…
recap-own-about = ワールドを開いて景色を探す
recap-shot = スクリーンショット…
recap-shot-about = ゲーム中にF2で撮影
# The same place from another side.
recap-other = 別の角度
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] 日の出
        [day] 昼
        [dusk] 日の入り
       *[night] 夜
    }
# For a screen reader: the button above.
recap-hour-is = 時間帯：{ $hour }
recap-looking = きれいな景色を探しています…
recap-drawing = 景色を描いています…
recap-no-3d = グラフィックカードがこのワールドを3Dで描けません。背景にはマップかスクリーンショットを使えます。
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = このスクリーンショットを開けませんでした：{ $error }
recap-shot-kind = PNGかJPGの画像ではありません
recap-shot-big = 画像が大きすぎます
# The title of the system's window that picks a file.
recap-shot-pick = スクリーンショット

## Finding a view oneself, in the world's 3D map

recap-own-hint = 気に入った景色を探してください。枠の中が画像に入ります。
recap-own-take = この景色にする
recap-own-leave = 選ばずに戻る

## Done with it

recap-copy = コピー
recap-copied = 画像をコピーしました。チャットに貼り付けられます。
recap-save = 画像を保存
# $file: the picture's name.
recap-saved = 画像は「ダウンロード」にあります：{ $file }
recap-save-failed = 画像を保存できませんでした：{ $error }
recap-show = フォルダーで見る
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = 画像。{ $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = ワールドのまとめ
