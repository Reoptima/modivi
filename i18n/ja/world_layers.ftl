# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = マップの色
world_layers-colors-blocks = ブロック
    .tip = 上から見たワールドです。草、水、砂、雪。
world_layers-colors-time = プレイヤーがいた場所
    .tip = 色が暖かいほど、プレイヤーが長くいた場所です。灰色の場所には誰も長くいませんでした。
world_layers-colors-age = プレイヤーが最後にいたとき
    .tip = プレイヤーがいた場所だけです。明るいほど最近、暗いほど昔です（ゲームが最後にその場所を保存した日で見ます）。誰も長くいなかった場所は灰色です。
world_layers-colors-size = ディスクの使用量
    .tip = 各チャンクがディスクをどれだけ使っているか。いちばん明るいものがいちばん重いものです。
world_layers-colors-edges = 作りかけの端
    .tip = オレンジのチャンクは、ゲームが作り始めただけのものです。誰かが通りかかった、ワールドの端にあります。消しても何も失いません。誰かが来たら、ゲームが作り終えます。
world_layers-colors-biome = バイオーム
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = マップに表示
world_layers-layer-marks = プレイヤー
world_layers-layer-more-marks = ベッド、死んだ場所、目印
world_layers-layer-opened = 開けたチェスト
    .tip = プレイヤーが開けて空にしたチェストや樽です。ここに来たという跡です。右の数は、それがあるチャンクの数です。
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = 高さ Y { $y } にあるものだけが見えます
world_layers-layer-deep = 地下の構造物
    .tip = 廃坑、古代都市、要塞など、地面の下の構造物です。点線で表示します。断面のときは、これがあってもなくても、その高さにある構造物だけが見えます。
world_layers-layer-spawners = モンスタースポナー
    .tip = 暗いかご：モンスターが出てくる場所です。マップを近づけると見えます。
world_layers-layer-finds = { world-finds }
world_layers-more = その他
    .tip = あまり使わないもの：開けたチェスト、地下の構造物、モンスタースポナー。
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = フェアプレイで非表示
# The game's keys, as switches under «Ещё».
world_layers-f3 = ポインターの詳細（F3）
    .tip = ゲームのデバッグ画面（F3）のように、ポインターの位置のブロック座標、チャンク、リージョンファイル、バイオームを表示します。
world_layers-borders = チャンクの境界（F3+G）
    .tip = ゲームの F3+G のように、どの縮尺でもチャンクの格子とリージョンの枠を表示します。
world_layers-in-chunks = 右の数は、それがあるチャンクの数です。
world_layers-closer = マップを近づけると見えます
world_layers-legend-little = 少し
world_layers-legend-much = 長く
world_layers-legend-nobody = 誰も長くいなかった場所
world_layers-age-nobody = ここにはまだ誰も長くいたことがありません。
world_layers-legend-edge = 作りかけのチャンク
world_layers-recent =
    { $days ->
        [7] この1週間に誰かがいた場所だけ
        [30] この1か月に誰かがいた場所だけ
        [90] この3か月に誰かがいた場所だけ
        [180] この半年に誰かがいた場所だけ
        [365] この1年に誰かがいた場所だけ
       *[all] 誰かがいたすべての場所
    }
    .tip = 左に動かすと、最近の場所だけが見えます。ほかは灰色になります。
world_layers-biome-line = { $name }：{ $n }チャンク
world_layers-biome-more = ほかに { $n }個のバイオーム
world_layers-biome-less = 少なく表示
world_layers-picture = マップを画像で保存（F2）
    .tip = このディメンションのマップ全体を、いま選んでいる色で、「ダウンロード」に画像として保存します。
world_layers-picture-saving = 画像を保存しています…
world_layers-picture-saved = 画像は「ダウンロード」にあります：{ $file }
world_layers-picture-none = まだ保存するものがありません。
world_layers-picture-failed = 画像を保存できませんでした：{ $error }
world_layers-bare = マップの上のものを全部隠す（F1）
    .tip = ゲームの F1 のように、マップの上のものが全部隠れて、マップだけになります。戻すには F1、Esc、またはマップの隅のボタン。

## Under the pointer
world_layers-spawner = モンスタースポナー、高さ { $y }
world_layers-group = { $name } とほか { $n } 個の構造物
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = そのほか: { $n }
world_layers-group-zoom = クリックすると地図が近づき、それぞれに印が付きます

world_layers-layer-traders = { world_things-group-traders }
    .tip = 取引する村人と行商人。アイコンをクリックすると取引が見られます。
world_layers-layer-pets = 名前付きモブとペット
    .tip = 名札を付けたモブと手なずけたモブ
