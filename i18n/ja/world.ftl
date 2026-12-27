# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = ワールドを読んでいます…
world-reading-n = ワールドを読んでいます：{ $all } のうち { $done }
world-head-land = ワールドの地形は { $size } あります
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = サーバーのワールド（見るだけ）。地形は { $size } あります
world-open-folder = ワールドのフォルダーを開く
world-tab-map = マップ
# The tab's tip in a server's world.
world-map-about = ワールドの地図を上からも3Dでも見られます。構造物、プレイヤー、そのベッド、スポーン地点がわかります。
world-tab-advancements = 進捗
world-advancements-about = このワールドでもう達成したものと残っているもの。ゲーム本体とMODの進捗を、プレイヤーごとに見られます。
world-tab-trim = 刈り込み
world-tab-copies = コピー
world-copies-about = コピーがあれば、ワールドを前の姿にもどせます。ゲームの中やバックアップ用Modで作ったコピーもここに出ます。
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = オーバーワールド
world-dim-nether = ネザー
world-dim-end = ジ・エンド

## The map's side: colours and height
world-legend-today = 今日

## Players and marks
world-player-unknown = 名前のないプレイヤー
world-mark-player = { $name }
world-mark-respawn = ベッドかリスポーンアンカー：{ $name }
world-mark-death = 最後に死んだ場所：{ $name }
world-mark-spawn = ワールドのスポーン地点
world-mark-waypoint = ウェイポイント「{ $name }」
world-mark-xaero-death = Xaero のウェイポイント：死んだ場所

## What does not appear in a world by itself
world-finds = 大事なもの
    .text = ワールドにひとりでには現れないもの。ゲームが構造物に自分で置くチェストやブロックは入りません。また現れるからです。刈り込みはこうした場所にさわりません。
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = ビーコン
    .line = ビーコン
world-find-diamond = ダイヤモンドブロック
    .line = ダイヤモンドブロック
world-find-netherite = ネザライトブロック
    .line = ネザライトブロック
world-find-shulker = シュルカーボックス
    .line = シュルカーボックス
world-find-items = 中に物が入ったチェストや樽
    .line = 中に物が入ったチェストや樽
world-find-portal = ネザーポータル
    .line = ネザーポータル
world-find-opened = 開けられたチェストや樽
    .line = 開けられたチェストや樽

## Under the pointer
world-here-nobody = ここにはプレイヤーが来ていません
world-here-time = プレイヤーがここにいた時間：{ $time }
world-here-unreadable = このチャンクは読めませんでした：さわりません
world-here-saved = 最後に来たのは { $when }
world-here-size = このチャンクは { $size }
world-here-size-big = このチャンクは 1 MB を超えています：専用の .mcc ファイルにあります
world-here-edge = 作りかけのチャンク：ゲームが作り始めただけです
world-minutes = { $n }分
world-hours = { $n }時間

## Structures
world-structure = { $kind ->
        [village] 村
        [mineshaft] 廃坑
        [stronghold] 要塞
        [fortress] ネザー要塞
        [bastion] 砦の遺跡
        [end_city] エンドシティ
        [mansion] 森の洋館
        [monument] 海底神殿
        [temple] 神殿
        [hut] ウィッチの小屋
        [igloo] イグルー
        [shipwreck] 難破船
        [ruins] 海底遺跡
        [trail_ruins] 旅路の遺跡
        [outpost] ピリジャーの前哨基地
        [ancient_city] 古代都市
        [trial_chambers] 試練の間
        [portal] 荒廃したポータル
        [treasure] 埋もれた宝
        [fossil] ネザーの化石
        [camp] 放棄されたキャンプ
       *[other] 構造物
    }
world-structure-mod = { $name } ({ $mod_name })
