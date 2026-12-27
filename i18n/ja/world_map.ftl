# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }、z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = マップはマウスでドラッグ、ホイールで近づけたり遠ざけたりします。場所をクリックすると、そこに何があるか見られます。
# The scale's line: $n blocks.
world_map-scale = { $n }ブロック

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = レイヤー
    .tip = マップの色と、マップに表示するもの
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = フェアプレイ
    .on = サバイバルと同じマップ：プレイヤーが見えた土地と、近づいた構造物だけ。それ以外は霧の中で、地下とスポナーは表示されず、断面はネザーだけ。クリックですべて表示。
    .off = マップをサバイバルと同じにする：プレイヤーが見えなかった所は霧で隠し、地下、スポナー、近づいていない構造物も隠します。
# Under the pointer, over land in fair play's fog.
world_map-fog = 霧の中：プレイヤーはここまで見ていません
world_map-bare-back = マップの上のものを元に戻す（F1 または Esc）
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = 移動ボタン
    .tip = 矢印、回転、上下、近づく・離れるをボタンで。マウスやキーが使いにくい人のためです。マウスとキーはボタンがなくても使えます。
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = ヒント
    .tip = 下のヒントを表示・非表示
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = リスト
    .tip = プレイヤー、目印、構造物、大事なもの、プレイヤーの跡
# For a screen reader: the map's name, and what is said after it.
world_map-map = ワールドのマップ
    .tip = 矢印キーでマップを動かし、プラスとマイナスで近づけたり遠ざけたりします。Home でプレイヤーの場所へ。M で3D表示を開きます。マップにあるものは、すべて「{ world_map-lists }」にもあります。
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = このワールドには保存された地形がありません。マップに表示するものがありません。
    .old = このワールドの地形は、とても古いゲーム（1.2 より前）の形式で保存されています。Modivi はこの形式を描けません。
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = プレイヤーへ（Home）
    .none = このディメンションにはプレイヤーがいません
world_map-whole = ワールド全体
world_map-nearer = 近づける（+）
world_map-farther = 遠ざける（-）
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = マップを左へ動かす（左矢印キー）
world_map-up = マップを上へ動かす（上矢印キー）
world_map-down = マップを下へ動かす（下矢印キー）
world_map-right = マップを右へ動かす（右矢印キー）

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = 高さ
world_map-height-top = 地表
    .tip = 空から見たように、上から見た地面です。
world_map-height-whole = 全体
    .tip = ネザー全体を切らずに表示します。
world_map-height-slice = 断面
    .tip = この高さより下にあるものが見えます。Xaero のミニマップの洞窟表示と同じです。
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D表示（M）：選んだチャンクのまわりの範囲（お試し）
    .back = マップに戻る（M または Esc）
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = ワールドの一部の3D表示
    .tip = 矢印キーと W A S D で動かし、Q と E で回し、R と F で傾け、プラスとマイナスで近づけたり遠ざけたりします。C でズーム、M か Esc で地図に戻ります。
# Along the view's bottom.
world_map-3d-hint = ドラッグで動かし、右ボタンでドラッグすると回し、ホイールで近づけたり遠ざけたりします。C でズーム、M でマップに戻ります。
world_map-3d-making = 範囲を組み立てています…
world_map-3d-empty = ここには保存された土地がありません。見せるものがありません。
world_map-3d-unsupported = このコンピューターのグラフィックカードでは3D表示ができません。
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = { $n } × { $n }チャンクの範囲を表示
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = 左に回す（Q）
world_map-3d-right = 右に回す（E）
world_map-3d-up = 上から見る（R）
world_map-3d-down = 横から見る（F）
world_map-3d-move-left = 左へ動かす（左矢印キーまたは A）
world_map-3d-move-ahead = 前へ動かす（上矢印キーまたは W）
world_map-3d-move-back = 後ろへ動かす（下矢印キーまたは S）
world_map-3d-move-right = 右へ動かす（右矢印キーまたは D）
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = 描画距離
    .tip = 周りの地形が各方向に約 { $n } ブロック見えます。近いほどグラフィックカードの負担が軽くなります。
world_map-3d-reach-near = 近く
world_map-3d-reach-middle = 中くらい
world_map-3d-reach-far = 遠く
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = 周回
    .tip = カメラが見ている点の周りを回ります
world_map-3d-fly = 飛行
    .tip = ゲームのスペクテイターのように自分で飛びます：W A S D、スペースで上へ、Shift で下へ
# A tick while flying: off, one walks.
world_map-3d-through = ブロックを通り抜ける
    .tip = チェックを外す（または N を押す）とクリエイティブのように飛べます：壁は通れず、スペースを2回で降りたり飛んだりします。
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D表示
    .tip = 空と時間帯、美しいグラフィック、表示するもの、品質。
world_map-3d-sky = 空
world_map-3d-show = 表示
world_map-3d-quality = 品質
world_map-3d-own = カスタム
world_map-3d-parts = 範囲と距離
world_map-3d-light-fancy = 美しいグラフィックでは光は常にオンです。
world_map-3d-hour-strip = 太陽をドラッグして時間帯を選びます。矢印キーで15分ずつ動きます。
world_map-3d-saving = 節約
    .tip = メモリとグラフィックカードの負荷を抑えます：8 × 8の範囲、近くの地形だけ。
world_map-3d-usual = 標準
    .tip = 16 × 16の範囲、遠くの地形すべて、その近い部分はブロックで表示。
world_map-3d-full = 最高
    .tip = 「標準」と同じで、ブロックの地形がずっと遠くまで見えます。
world_map-3d-size = 範囲
world_map-3d-fine = 遠くの地形
    .tip = 周囲{ $n }ブロックまで本物のブロックの質感と木で表示（0は色と高さだけ）
world_map-3d-fine-plain = 簡易
world_map-3d-fine-blocks = ブロック
world_map-3d-fine-all = ブロック（さらに遠く）
world_map-3d-things = モブとアイテム
    .tip = 動物、モンスター、村人、防具立て、額縁、絵画、落ちているアイテムを、ゲームが保存した場所に表示します。
world_map-3d-roof = ネザーの天井
    .tip = ネザー全体をおおう岩盤の層と、その上にあるもの。天井がないと、上から下の洞窟が見えます。
world_map-3d-thing-baby = 子ども
world_map-3d-thing-tame = 手なずけ済み
world_map-3d-thing-health = 体力：{ $n }
world_map-3d-thing-wears = 装備：{ $list }
world_map-3d-thing-inside = 中身：{ $list }
world_map-3d-hour = 時間帯
    .tip = この表示だけのもので、ワールド自体は何も変わりません。
world_map-3d-hour-plain = いつも明るい
world_map-3d-hour-world = ワールドと同じ
world_map-3d-hour-dawn = 日の出
world_map-3d-hour-noon = 昼
world_map-3d-hour-dusk = 日の入り
world_map-3d-hour-night = 夜
world_map-3d-fancy = 美しいグラフィック
    .tip = 太陽の影、やわらかな光、波と反射、雲、天気。グラフィックカードの負荷が大きく増え、Modiviの使うメモリも増えます。
world_map-3d-fancy-none = このパソコンのグラフィックカードでは美しいグラフィックを表示できません。
world_map-3d-weather-clear = 晴れ
world_map-3d-weather-cloudy = くもり
world_map-3d-weather-rain = 雨
world_map-3d-weather-snow = 雪
world_map-3d-shoot = ボタンなしの画像を「ダウンロード」に保存（F2）
world_map-3d-light = ゲームと同じ光
    .tip = 松明・溶岩・窓がワールドに保存されたとおりに照らします。洞窟が真っ暗になることはありません。
world_map-3d-moving = 水、火、葉、草が動く
    .tip = オンの間、グラフィックカードは常に動きます。
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = クリックで中身を見る
world_map-3d-chest-right = 右クリックで中身を見る
world_map-3d-chest-player-click = クリックで持ち物を見る
world_map-3d-chest-player-right = 右クリックで持ち物を見る
world_map-3d-chest-none = ここには開けるものがありません。
world_map-3d-chest-player = プレイヤー
world_map-3d-chest-worn = 装備
world_map-3d-chest-hand = オフハンド
world_map-3d-chest-carried = インベントリ
world_map-3d-chest-ender = エンダーチェスト
world_map-3d-chest-ender-of = エンダーチェスト：{ $who }
world_map-3d-chest-more = 手とその他
world_map-3d-chest-taken = { $all }マス中{ $n }マス使用
world_map-3d-chest-hint = 角の小さなマスは、中に何か入っている印です。クリックで開き、Escで戻ります。
world_map-3d-chest-free = { $name }：空
world_map-3d-chest-look = { $name }（見た目用）
world_map-3d-chest-place = { $place ->
    [head] 頭
    [chest] 胴
    [legs] 脚
    [feet] 足
   *[hand] オフハンド
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = 耐久値：{ $left } / { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }、{ $n } ブロック
world_map-3d-north = 北を向く
world_map-3d-surface = 地表へ
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }、{ $way ->
        [north] 北
        [east] 東
        [south] 南
       *[west] 西
    }向き
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }、{ $way ->
        [north] 北
        [east] 東
        [south] 南
       *[west] 西
    }向き、毎秒 { $speed } ブロック
# Buttons while flying.
world_map-3d-rise = 上へ（スペース）
world_map-3d-sink = 下へ（Shift）
world_map-3d-faster = 速く（プラスまたはホイール）
world_map-3d-slower = 遅く（マイナスまたはホイール）
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    ビューをクリックするとマウスで見回せます（Esc で解除）。W A S D で飛び、スペースと Shift で上下、Ctrl で速く、ホイールで速さを変えます。C でズーム、M でマップに戻ります。{ $mode ->
        [through] N でクリエイティブのようにブロックの間を飛びます。
       *[soars] スペースを2回で歩き、N でブロックを通り抜けます。
    }
world_map-3d-walk-hint = ビューをクリックするとマウスで見回せます（Esc で解除）。W A S D で歩き、スペースでジャンプ、Ctrl で走り、Shift でスニークします。C でズーム、M でマップに戻ります。スペースを2回で飛び、N でブロックを通り抜けます。
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = 成熟
world_map-3d-grown = { $n }%成長
world_map-3d-power = 信号：{ $n }/15
world_map-3d-honey = ハチミツ：{ $n }/{ $all }
world_map-3d-zoom = ズーム（C長押し、ホイールで調整）
world_map-3d-gate-none = このポータルの先にはまだ誰も行っていません：{ $place }
world_map-3d-gate-click = クリックするとポータルを通れます
world_map-3d-gate-right = 飛び込むか右クリックでポータルを通れます
world_map-3d-live = ワールドはゲームで開かれています。ゲームが保存するたびに表示が更新されます。
    .server = サーバーが起動しています。ワールドが保存されるたびに表示が更新されます。
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } のリスポーン地点です
world_map-3d-respawn-someone = 誰かのリスポーン地点です（プレイヤー名は不明）
world_map-3d-loot = まだ誰も開けていません：開けたときにゲームが戦利品を入れます。
world_map-3d-empty-inside = 中は空です
world_map-3d-more = …ほか { $n } 種類
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks }チャンク、{ $faces }面、テクスチャ{ $pictures }枚、グラフィックカード上で{ $size }、{ $ms }ミリ秒で組み立て

world_map-3d-trader-right = 右クリックで取引を見る
