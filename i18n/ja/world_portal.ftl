# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = ポータル
    .tip = ネザーへ行くポータルと戻るポータルです。右の数字はポータルの数です。マップのポータルをクリックすると、どこにつながるか見られます。

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] ネザーへのポータル
        [overworld] オーバーワールドへのポータル
       *[other] ネザーポータル
    }
world_portal-looking = ポータルがどこにつながるか調べています…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] ネザー側の出口：x { $x }、z { $z } あたり
       *[overworld] オーバーワールド側の出口：x { $x }、z { $z } あたり
    }
# $x, $z: the portal the game takes there.
world_portal-found = そこにはもうポータルがあります：x { $x }、z { $z }。ゲームはそこにつなげます
world_portal-none = 近くにポータルはありません：ゲームが新しく作ります
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] ネザーにはまだ誰も行っていません。このポータルに入ると、ゲームが x { $x }、z { $z } あたりに出口を作ります
       *[overworld] オーバーワールドにはまだ誰も行っていません。このポータルに入ると、ゲームが x { $x }、z { $z } あたりに出口を作ります
    }
world_portal-show = 表示
    .tip = { $to ->
        [nether] この場所でネザーを開く
       *[overworld] この場所でオーバーワールドを開く
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] ネザーではこの場所は x { $x }、z { $z } あたりです
       *[overworld] オーバーワールドではこの場所は x { $x }、z { $z } あたりです
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] オーバーワールドのポータルはここにつながります
       *[nether] ネザーのポータルはここにつながります
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = ゲームはここでポータルを探します：各方向に { $n }ブロック
world_portal-taken = ゲームはこのポータルにつなげます

## More of a portal in a chunk's card
world_portal-gone = ここにはもうポータルがありません。Modivi がマップを読んだあとに壊されました。
world_portal-one = x { $x }、y { $y }、z { $z } のポータル
world_portal-unseen = ゲームはこのポータルを認識していません。ワールドの記録にないためです。プログラムでワールドを編集するとこうなることがあります。いったん消してもう一度火をつけると、認識されます。
world_portal-either = そこには同じ近さのポータルが 2 つあります。ゲームはどちらかを選びます
world_portal-depends = ポータルのどこに立つかで変わります：
world_portal-way = { $end ->
        [west] 西の端：
        [east] 東の端：
        [north] 北の端：
        [south] 南の端：
       *[some] ある部分：
    }{ $what ->
        [place] 場所のポータルへ
        [own] 新しく作るポータルへ
        [portal] x { $x }、y { $y }、z { $z } のポータルへ
        [either] x { $x }、y { $y }、z { $z } など、同じ近さの 2 つのポータルのどちらかへ
       *[new] ゲームが x { $x }、z { $z } に新しく作ります
    }
world_portal-mine = 壊す予定
world_portal-mine-place = 選んだポータル
world_portal-mine-new = 新しく作るポータル

## «Где строить портал», the planner
world_portal-plan = ポータルをどこに作るか
    .tip = 行きも帰りも同じペアでつながるように、ポータルを作る場所を示します
world_portal-plan-off = ネザーポータルがつなぐのはオーバーワールドとネザーだけです。ジ・エンドと MOD のディメンションは Modivi では計算しません
world_portal-done = 完了
    .tip = 「{ world_portal-plan }」を閉じる（Esc）
world_portal-at = { $side ->
        [nether] ネザーのポータル
       *[overworld] オーバーワールドのポータル
    }
world_portal-field = { $of ->
        [own] 新しく作るポータル、{ $k }
       *[place] 場所、{ $k }
    }
world_portal-field-y = ポータルに立ったときの足の高さ（入口のいちばん下の段）。F3 画面の Y と同じです
world_portal-copy = コピー
world_portal-copied = コピーしました
world_portal-copy-named = { $button }：x { $x }、y { $y }、z { $z }
world_portal-pick = またはポータルを選ぶ
world_portal-pick-row = x { $x }、z { $z }：{ $n } ブロック
world_portal-ready = 既存のポータル { $w } × { $h }、{ $axis } 方向
world_portal-road = { $side ->
        [nether] { $from ->
            [player] プレイヤーから：ネザーで { $nether } ブロック。オーバーワールドでは { $walk } ブロックです
           *[spawn] スポーン地点から：ネザーで { $nether } ブロック。オーバーワールドでは { $walk } ブロックです
        }
       *[overworld] { $from ->
            [player] プレイヤーから：歩いて { $walk } ブロック、ネザー経由なら約 { $nether } ブロック
           *[spawn] スポーン地点から：歩いて { $walk } ブロック、ネザー経由なら約 { $nether } ブロック
        }
    }
world_portal-there-side = { $side ->
        [nether] ネザー側
       *[overworld] オーバーワールド側
    }
world_portal-build = ここにポータルを作りましょう：x { $x }、y { $y }、z { $z }
world_portal-square = [ゲームが探す範囲](term-portal-search)：この点を囲む { $n } × { $n } の正方形、高さはどこでも
world_portal-empty = ここにはポータルがありません。ゲームが点のそばに新しく作ります
world_portal-row = x { $x }、y { $y }、z { $z } のポータル：{ $to ->
        [place] 場所から
       *[point] 点から
    } { $n } ブロック{ $taken ->
        [yes] 、ゲームはこれを選びます
       *[no] {""}
    }
world_portal-break = 壊す予定
    .tip = このポータルがないものとして計算し、壊し方を説明します
world_portal-own = ここに自分で作る
    .tip = この点に、4 × 5 の枠に入った 2 × 3 の新しいポータルを計画に加えます。位置は入力欄か「{ world_portal-own-elsewhere }」で直せます。
world_portal-along = { $axis } 方向
world_portal-floor-fair = まだ誰も行っていない場所です。フェアプレイでは、どんな床かを Modivi は見せません
world_portal-floor-here = 床の上にあります：Y { $y }
world_portal-floor = 近くの床：Y { $y }（点より { $n } ブロック{ $way ->
        [higher] 上
       *[lower] 下
    }）
world_portal-floor-set = 床に置く
world_portal-floor-none = 点の近くに床がありません
world_portal-lava = この場所の下に溶岩があります
world_portal-show-there = { $side ->
        [nether] ネザーで見る
       *[overworld] オーバーワールドで見る
    }
world_portal-show-place = 場所を見る
world_portal-failed = ワールドを読めませんでした。もう一度試します
world_portal-to-there = 行き：{ $what ->
        [place] 場所のポータルへ
        [own] 新しく作るポータルへ
        [portal] x { $x }、y { $y }、z { $z } のポータルへ
        [either] x { $x }、y { $y }、z { $z } など、同じ近さの 2 つのポータルのどちらかへ
       *[new] ゲームが x { $x }、z { $z } に新しく作ります
    }
world_portal-to-there-depends = 行き：ポータルのどこに立つかで変わります
world_portal-back-from = x { $x }、y { $y }、z { $z } のポータルから：
world_portal-back = 帰り：{ $what ->
        [place] ここに戻ります。ペアが合っています
        [own] 新しく作るポータルへ。これは[一方通行のポータル](term-portal-one-way)です
        [portal] x { $x }、y { $y }、z { $z } のポータルへ。これは[一方通行のポータル](term-portal-one-way)です
        [either] x { $x }、y { $y }、z { $z } など、同じ近さの 2 つのどちらかへ。[一方通行のポータル](term-portal-one-way)かもしれません
       *[new] ゲームが x { $x }、z { $z } に新しく作ります。これは[一方通行のポータル](term-portal-one-way)です
    }
world_portal-back-depends = 帰り：ポータルのどこに立つかで変わります
world_portal-pair-ok = ペアが合っています
world_portal-fix-build = ペアを合わせるには、ちょうど x { $x }、y { $y }、z { $z } に自分のポータルを作りましょう
world_portal-fix-break = ペアを合わせるには、{ $side ->
        [nether] ネザー
       *[overworld] オーバーワールド
    }の x { $x }、y { $y }、z { $z } のポータルを壊しましょう
world_portal-fix-none = 1 回の手順ではペアになりません。別の場所を試すか、近くのポータルを壊しましょう
world_portal-changes = ほかに変わること：
world_portal-change = { $side ->
        [nether] ネザー
       *[overworld] オーバーワールド
    }の x { $x }、z { $z } のポータルは、{ $was ->
        [place] 場所のポータル
        [own] 新しく作るポータル
        [portal] x { $ox }、z { $oz } のポータル
        [new] ゲームが作るはずだった新しいポータル
       *[some] いくつかの場所
    }ではなく、{ $will ->
        [place] 場所のポータル
        [own] 新しく作るポータル
        [portal] x { $wx }、z { $wz } のポータル
        [new] ゲームが作る新しいポータル
       *[some] 立つ位置によって違う場所
    }につながるようになります
world_portal-note = { $side ->
        [nether] ネザー
       *[overworld] オーバーワールド
    }の x { $x }、y { $y }、z { $z } のポータルを壊す
world_portal-note-way = { $how ->
        [portal] 今は x { $px }、z { $pz } のポータルがそこにつながっています
        [here] 場所から { $n } ブロック
       *[near] あなたのポータルの行き先の点から { $n } ブロック
    }
world_portal-note-take = 火打石と打ち金かファイヤーチャージ、それに黒曜石を 10 個持っていきましょう。向こう側のポータルを壊すと、新しいポータルに火をつけるまで帰り道がなくなります。
world_portal-note-pick = 枠をいちばん早く壊せるのはダイヤモンドのツルハシかネザライトのツルハシで、1 ブロック約 9 秒です。鉄のツルハシなら約 40 秒、素手なら約 4 分かかります。角以外の枠のブロックをどれか 1 つ壊しましょう。
world_portal-note-order = 先に自分のポータルを作って火をつけ、それからこれを壊しましょう。そうすれば帰り道がいつもあります。
world_portal-saved = すべてワールドを最後に保存したときのままです。数えるのはオーバーワールドとネザーだけで、ジ・エンドと MOD のディメンションは Modivi では計算しません。
world_portal-live = ゲームが開いています。ワールドは 5 分ごとに保存され、シングルプレイではポーズ中（Esc）にも保存されます。今つけたり壊したりしたポータルは、保存後に Modivi に表示されます。

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = ポータル1つ
world_portal-mode-road = ネザー経由の道
    .tip = オーバーワールドの2つの場所と、そのあいだのネザー経由の道：ポータルをどこに作るか、どれだけ歩くか、どちらへ進むか
world_portal-route-end = { $n ->
        [1] 出発
       *[other] 到着
    }
world_portal-route-at = { $built ->
        [yes] ポータル：x { $x }、y { $y }、z { $z }
       *[no] 新しいポータル：x { $x }、y { $y }、z { $z }
    }
world_portal-route-details = くわしく
    .tip = この場所を「{ world_portal-mode-one }」で開く：近くのポータル、「{ world_portal-break }」、床、持っていくもの
world_portal-route-of = ネザー経由の道の場所 { $n }
world_portal-route-pair = { $how ->
        [ok] ペアが合っています：ネザーでは x { $x }、y { $y }、z { $z }
        [own] ペアが合っています：ネザーでは新しく作るポータル x { $x }、y { $y }、z { $z }
        [new] ネザーにはまだポータルがありません：ゲームが x { $x }、y { $y }、z { $z } から16ブロック以内に新しく作ります。正確な場所は前もってわかりません
        [cross] ペアが合いません：ネザーでは場所 { $other } のポータル（x { $x }、y { $y }、z { $z }）につながります
        [cross-back] ペアが合いません：帰りは場所 { $other } に出ます
        [back] ペアが合いません：帰りは x { $x }、y { $y }、z { $z } のポータルに出ます。これは[一方通行のポータル](term-portal-one-way)です
        [back-new] ペアが合いません：帰りはゲームが x { $x }、z { $z } に新しいポータルを作ります。これは[一方通行のポータル](term-portal-one-way)です
        [either] ネザーでは、x { $x }、y { $y }、z { $z } にある同じくらい近い2つのポータルのどちらか：どちらになるかは前もってわかりません
       *[depends] どこにつながるかは、ポータルのどこに立つかで変わります：「{ world_portal-route-details }」を見てください
    }
world_portal-route-passed = { $far ->
        [yes] 新しく作るポータルはゲームに見つけてもらえません：点 x { $x }、z { $z } から16ブロックより遠いからです
       *[no] 新しく作るポータルは使われません：x { $x }、y { $y }、z { $z } のポータルのほうが点に近いからです
    }
world_portal-route-cross = 両端が混ざります：ネザーで場所1と場所2のポータルを探す範囲が重なっています。
world_portal-route-fragile = ネザーで場所1と場所2の探す範囲が重なっています。場所 { $n } のネザーのポータルがあるあいだは、ペアは合っています。壊すと、場所 { $n } は場所 { $other } のポータルにつながります。
world_portal-route-edge = { $way ->
        [there] 場所 { $n } のネザーでの点がワールドの境界にぶつかります：ゲームは点を境界に寄せます。
       *[back] 場所 { $n } の帰り道がワールドの境界にぶつかります：ゲームは点を境界に寄せるので、ペアが合わないかもしれません。
    }
world_portal-route-title = ネザーの道
world_portal-route-straight = まっすぐ：{ $dir ->
        [n] 北
        [ne] 北東
        [e] 東
        [se] 南東
        [s] 南
        [sw] 南西
        [w] 西
       *[nw] 北西
    }へ { $n } ブロック
    .tip = F3画面の Facing の行の最初の数が約 { $yaw } になる向きに進みます。帰りは約 { $back }。
world_portal-route-height = { $way ->
        [up] { $n } 上がる
        [down] { $n } 下がる
       *[flat] 平ら
    }：ネザーのポータルの高さは { $a } と { $b }
world_portal-route-height-unknown = 道の高さは、ネザーにポータルができてからわかります
world_portal-route-axes = x と z に沿って { $n } ブロック：{ $xdir ->
        [e] 東
       *[w] 西
    }へ x { $x } まで、次に{ $zdir ->
        [s] 南
       *[n] 北
    }へ z { $z } まで
world_portal-route-compare = ネザー経由なら距離は { $k } 分の 1：オーバーワールドではまっすぐ { $w } ブロック
world_portal-route-compare-not = { $way ->
        [little] ネザー経由でも少ししか短くなりません
       *[not] ネザー経由でも短くなりません
    }：オーバーワールドではまっすぐ { $w } ブロック
world_portal-route-run = 走ると約 { $fast } { $fastm ->
        [yes] 分
       *[no] 秒
    }（オーバーワールドなら { $slow } { $slowm ->
        [yes] 分
       *[no] 秒
    }）
world_portal-route-both = 両方のペアを確実に合わせるには、ネザーの点ちょうどに自分のポータルを作ってください。
world_portal-route-build-both = 両方作る
world_portal-route-over = オーバーワールドで { $n } ブロック
world_portal-route-overlap = 範囲が重なっています
world_portal-route-ok = 両方のペアが合っています
world_portal-route-bad = 場所 { $n }：ペアが合いません

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] 場所 1 を置く：出発するところ
           *[other] 場所 2 を置く：行き先
        }
        [point-again] { $n ->
            [1] 場所 1 を置き直す：出発するところ
           *[other] 場所 2 を置き直す：行き先
        }
        [place] ポータルの場所を置く
        [place-again] ポータルの場所を置き直す
        [own] { $side ->
            [nether] ネザーに自分のポータルを置く
           *[overworld] オーバーワールドに自分のポータルを置く
        }
       *[point-own] 場所 { $n } の自分のポータルをネザーに置く
    }
world_portal-put-how = { $how ->
        [map] マップかポータルをクリックしてください。
        [keys] 矢印キーでマップを動かし、Enter で中央の十字に置きます。
        [square] 四角の中をクリックしてください。ゲームはそこで見つけます。
        [block] ブロックをクリックしてください。
        [aim] 十字をブロックに合わせてクリックするか、Enter を押してください。
       *[catch] ビューをクリックするとマウスで見回せます。それから十字をブロックに合わせてクリックしてください。すぐに Enter を押すと中央のブロックに置きます。
    }{ $esc ->
        [mouse] Esc でマウスを解除します。
        [again] Esc で元のままにします。
       *[off] Esc で取り消します。
    }
world_portal-put-elsewhere = { $what ->
        [point] 道の場所はオーバーワールドに置きます。
        [place] { $side ->
            [nether] この場所はネザーにあります。
           *[overworld] この場所はオーバーワールドにあります。
        }
       *[own] { $side ->
            [nether] 自分のポータルはネザーに置きます。
           *[overworld] 自分のポータルはオーバーワールドに置きます。
        }
    }
world_portal-put-here = { $at ->
        [portal] ここに：ポータル x { $x }、y { $y }、z { $z }
        [gem] ここに：チャンク内のポータル x { $x }、z { $z }
        [solid] ここに：{ $name }、x { $x }、y { $y }、z { $z }
        [spot] ここに：x { $x }、y { $y }、z { $z }
       *[block] ここに：x { $x }、z { $z }
    }
world_portal-put-off = { $again ->
        [yes] 元のままです
       *[no] 何も置いていません
    }
world_portal-again = 置き直す
world_portal-put-start = 置く
world_portal-player = プレイヤーの位置
    .tip = ワールドを最後に保存したときにプレイヤーがいた場所
world_portal-player-at = x { $x }、z { $z }
world_portal-by-coords = 座標で
world_portal-typed = 座標 { $k }
world_portal-own-elsewhere = 別の場所に置く
world_portal-own-at-point = 点 x { $x }、z { $z } に
world_portal-place-word = ポータルの場所
world_portal-route-state = { $state ->
        [put] 置いています
        [again] 置き直しています
        [wait] 場所 { $n } のあとで置きます
       *[none] まだ置いていません
    }
world_portal-route-later = 両方の場所を置くと、道が表示されます。
world_portal-route-own = ネザーの自分のポータル · 置いています
world_portal-route-badge = { $n ->
        [1] 場所 1、出発するところ。クリックで置き直します。
       *[other] 場所 2、行き先。クリックで置き直します。
    }
world_portal-route-click = 場所を置き直すには、カードの「{ world_portal-again }」か、マップ上の印をクリックします。チャンクのカードは「{ world_portal-done }」を押すと戻ります。
world_portal-click = 場所や自分のポータルは、カードのボタンで置き直せます。チャンクのカードは「{ world_portal-done }」を押すと戻ります。
