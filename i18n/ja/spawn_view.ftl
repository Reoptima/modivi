# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = モンスターが湧く場所
    .tip = ゲームがモンスターをスポーンさせられる場所：適した床、2ブロックの高さ、暗さ。明るさはワールドを最後に保存したときのものです。
spawn_view-always = いつでも：昼でも暗い
spawn_view-night = 夜と雷雨のときだけ
    .tip = 地上ではほぼすべての土地です。チェックを外すと、洞窟と暗い隅だけが残ります。
spawn_view-nether = ここにモンスターが入れる
spawn_view-end = ここにエンダーマンが湧ける
spawn_view-nether-words = ネザーでは明るさはほとんど関係ありません。ゾンビピグリン、ガスト、マグマキューブ、ピグリン、ホグリンは溶岩や松明のそばにも湧きます。スケルトン、ウィザースケルトン、エンダーマンは、ブロックの明るさが7以下の場所だけです。
spawn_view-unknown-dim = Modiviはこのディメンションのルールを知りません：オーバーワールドと同じように表示しています。
spawn_view-peaceful = このワールドでは今モンスターが湧きません：難易度がピースフルです。湧くはずの場所を示しています。
spawn_view-off = このワールドでは今モンスターが湧きません：ゲームルールでそう決められています。湧くはずの場所を示しています。
spawn_view-old = 古いバージョンのゲームのワールドです：そのころはブロックの弱い明かり（7まで）でもモンスターが湧きました。
spawn_view-saved-minutes = { $n ->
        [0] 明るさはたった今ワールドを保存したときのもの
       *[other] 明るさは{ $n }分前にワールドを保存したときのもの
    }
spawn_view-saved-hours = 明るさは{ $n }時間前にワールドを保存したときのもの
spawn_view-saved-days = 明るさは{ $n }日前にワールドを保存したときのもの
spawn_view-game-open = ゲームが開いています：5分ごとにワールドを保存します。
    .server = サーバーが起動しています：5分ごとにワールドを保存します。
spawn_view-unlit = { $n }個の[チャンク](term-chunk)で明るさが計算されていません：そこには何も示されていません。誰かが近づくとゲームが計算します。
spawn_view-why = [ここが示されていない理由](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = モンスター：いつでも
spawn_view-here-night = モンスター：夜だけ
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = レイヤーを見るにはマップを拡大してください。
spawn_view-fair-cut = フェアプレイでは、レイヤーは断面なしのときだけ表示されます。断面だと、プレイヤーがまだ行っていない洞窟が見えてしまうからです。
