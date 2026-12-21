study_view-name = 調べる
    .tip = 定規と枠：2か所のあいだに何ブロックあるか、枠の中に何があるか、鉱石はどこか、何が育っているか。
study_view-done = 完了
    .tip = 定規と枠を閉じる（Esc）
study_view-ruler = 定規
study_view-frame = 枠
study_view-hint = { $mode ->
        [fly] 照準をブロックに合わせてクリックするか Enter を押すと、
       *[orbit] ブロックをクリックするか、ブロックを指して Enter を押すと、
    }{ $what ->
        [ruler] { $step ->
            [second] そこが定規の2つ目の点になります。
           *[first] そこが定規の1つ目の点になります。
        }
       *[frame] { $step ->
            [second] そこが枠の2つ目の角になります。
           *[first] そこが枠の1つ目の角になります。
        }
    }{ $mode ->
        [fly] Esc でマウスを放し、もう一度 Esc で閉じます。
       *[orbit] Esc で閉じます。
    }

study_view-said-point = 点：x { $x }、y { $y }、z { $z }
study_view-said-frame = 枠 { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole }.{ $tenth }
    }
study_view-point = 点 { $n }：x { $x }、y { $y }、z { $z }
study_view-ruler-hint = 2つのブロックをクリックすると、定規がそのあいだの距離を示します。
study_view-diff = 差
study_view-with-ends = 両端を含むブロック数
study_view-along-x = x 方向（東–西）
study_view-along-y = y 方向（高さ）
study_view-along-z = z 方向（南–北）
study_view-straight = 直線距離：{ $tenth ->
        [0] { $whole } ブロック
       *[other] { $whole }.{ $tenth } ブロック
    }
study_view-copy-points = 座標
    .tip = 2つの点の座標をコピー
study_view-go-second = 2つ目の点へ
    .tip = 3D表示が2つ目の点へ移動します。
study_view-reset = リセット
study_view-copied = コピーしました

study_view-frame-hint = 2つのブロックをクリックすると、それが枠の角になります。中のものはすべて数えます。岩の中も含みます。
study_view-frame-second = 次に2つ目の角をクリックしてください。
study_view-size = { $x } × { $y } × { $z }、{ $cells } マス
study_view-sides = 辺
    .tip = 枠の各辺を正確なブロック数だけ動かす
study_view-new = 新しい枠
    .tip = この枠を消して別の枠を置く
study_view-edge = これ以上枠を広げられません。読み込まれたブロックはそこまでです。視点を動かすか、「{ world_map-3d-looks }」でもっと広い範囲を選んでください。
study_view-reading = 中身を数えています…
study_view-west = 西
study_view-east = 東
study_view-bottom = 下
study_view-top = 上
study_view-north = 北
study_view-south = 南
study_view-less = { $side }：1ブロック減らす
study_view-more = { $side }：1ブロック増やす
study_view-handle = { $side }：ドラッグして枠のこの辺を動かす

study_view-tab-blocks = ブロック · { $n }
study_view-tab-things = アイテム · { $n }
study_view-tab-ore = 鉱石 · { $n }
study_view-tab-farm = 農場

study_view-row-read = { $name }：{ $n }
study_view-row-read-more = { $name }：{ $n }（{ $more }）
study_view-stacks = { $rest ->
        [0] { $stacks } スタック
       *[other] { $stacks } スタックと { $rest }
    }
study_view-copy-list = リストでコピー
    .tip = メモやチャットに貼れるようにリストをコピー

study_view-total = 合計 { $n } ブロック：{ $slots } スロット{ $fits ->
        [1] 、インベントリに入ります。
       *[0] 、シュルカーボックス { $boxes } 個分です。
    }
study_view-blocks-note = ゲームと同じ数え方です。ドアやベッドは2マスで1個、2段重ねのハーフブロックは2個。空気・水・溶岩は数えません。

study_view-holders = 枠の中の入れ物：{ $n } 個
study_view-things-note = シュルカーボックスの中身も含みます。アイテムをクリックすると、枠がその場所を示します。

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = いちばん多いのは { $at }
study_view-ore-by-height = 高さごとの{ $name }
study_view-ore-deep = うち深層岩：{ $n }
study_view-ore-all = すべての鉱石を表示
study_view-ore-note = 枠の中では鉱石だけが見えます。鉱石をクリックすると、それだけが残り、下にどの高さに多いかが出ます。

study_view-mobs = 動物とモブ
study_view-young = 子ども { $n }
study_view-crops = 作物
study_view-ripe = 実ったもの { $n }
study_view-farm-note = 実ったもの＝もう収穫できるもの。

study_view-saved = すべてワールドを最後に保存したときの状態です。
