# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = 刈り込みでなくなります
world_trim-here-picked = なくなります：手でえらびました
world_trim-here-important = なくなります：手でえらびましたが、ここに大事なものがあります
world_trim-here-pinned = 残します：手で固定しました
world_trim-here-guarded = 残します：近くに大事なものがあります
world_trim-here-stays = { $n ->
        [0] 残ります：時間では何も取りのぞきません
       *[other] 残ります：プレイヤーがここに { $n }分より長くいました
    }
world_trim-here-recent = 残ります：最近だれかが来ました
world_trim-here-played = 残ります：遊んだ場所から { $n }チャンク以内です
world_trim-here-finished = 残ります：ゲームがこの場所を作り終えました
world_trim-here-unreadable = 残します：読めませんでした

## The ways to trim
world_trim-ways = 刈り込みかた
world_trim-way-gentle = やさしく
    .text = ゲームが作りかけのままにした、ワールドの端だけです。
world_trim-way-usual = ふつう
    .text = プレイヤーがいた時間が { $minutes }分より短く、遊んだ場所から { $margin }チャンクより遠い場所です。大事なもののまわり { $radius }チャンクはさわりません。
world_trim-way-strong = しっかり
    .text = プレイヤーがいた時間が { $minutes }分より短い場所です。大事なもののまわり { $radius }チャンクはさわりません。
world_trim-way-stronger = とてもしっかり
    .text = プレイヤーがいた時間が { $minutes }分より短い場所です。大事なもののまわり { $radius }チャンクはさわりません。
world_trim-way-own = 自分で
    .text = 「{ world_trim-tune }」で決めたとおりです。
world_trim-tune = 調整する
world_trim-tune-edges = 「{ world_trim-way-gentle }」では時間と最後に来た日は数えません。作りかけの端だけがなくなります。

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = ルールが何と言っても、このチャンクは残ります
world_trim-card-cut = { world_trim-tool-cut }
    .tip = ルールが残しても、このチャンクはなくなります
world_trim-card-rules = ルールにまかせる
    .tip = なくなるか残るかは、上のルールで決まります

## Trimming
world_trim-title = 地形の刈り込み
    .text = プレイヤーがほとんど行かなかった場所をワールドから取りのぞき、ワールドを小さくします。あとでそこへ行くと、ゲームがその場所をプレイヤーが来る前の姿でつくり直します。
world_trim-time = { $n ->
        [0] 時間では何も取りのぞかない
       *[other] プレイヤーがいた時間が { $n }分より短い場所を取りのぞく
    }
world_trim-radius = プレイヤー、ベッド、目印、大事なもののまわりはさわらない：{ $n }チャンク（{ $blocks }ブロック）
    .tip = チャンクは 16 × 16 ブロックのワールドの区画です。チェストや樽は自分のチャンクだけを守ります。
world_trim-margin = { $n ->
        [0] 遊んだ場所のまわりに余白を残さない
       *[other] 遊んだ場所のまわり { $n }チャンクを残す
    }
    .tip = プレイヤーが上の時間以上いた場所です。そのまわりの土地はそこから見えて、プレイヤーのまわりにはゲームやModがどのみち作ります。作りかけの端はここでも消えます。
world_trim-margin-from = { $who ->
        [mod] { $name } がプレイヤーのまわり { $far }チャンクまで土地を作ります。
        [lan] { $name } がプレイヤーのまわり { $far }チャンクまで土地を作ります（ワールドを「LANに公開」したときか、サーバーのとき）。
       *[game] ゲームがプレイヤーのまわり { $far }チャンクまで土地を作ります。設定の「描画距離」の値です。
    }
world_trim-opened = 開けたチェストを残す
    .tip = チェストを開けただけで立ち去った場所です。チェックを外すとそこも消えることがあり、また閉じたチェストが置かれます。
world_trim-age = { $n ->
        [0] 最後に誰かが来た日は問わない
        [7] そして1週間誰も来ていない所
        [30] そして1か月誰も来ていない所
        [90] そして3か月誰も来ていない所
        [180] そして半年誰も来ていない所
        [365] そして1年誰も来ていない所
       *[other] そして { $n }日誰も来ていない所
    }
    .tip = 最近誰かが来た場所は、そこにいた時間が短くても残します。
world_trim-all = すべてのディメンションで
    .tip = { world_trim-ask-all }
world_trim-hand = 手でえらぶ
    .text = 「{ world_trim-tool-keep }」か「{ world_trim-tool-cut }」をえらんで、マップの上でマウスを動かしてください。または、チャンクをクリックして、そのカードで決めてください。
world_trim-tool-look = 見る
world_trim-tool-keep = 残す
world_trim-tool-cut = 取りのぞく
world_trim-tool-erase = 印を消す
world_trim-brush = ブラシ：
world_trim-brush-frame = 枠
    .tip = ドラッグで囲むか、対角の2点をクリックします。キーボードでは各角で Enter を押します。矢印キーで中心が1チャンク移動し、Esc で最初の角を取り消せます。
world_trim-hand-count = 固定：{ $keep }、手で取りのぞく：{ $cut }
world_trim-hand-clear = 印をリセット
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = 元に戻す
    .tip = 元に戻す：{ $step }
    .none = 元に戻せるものはありません。
world_trim-redo = やり直す
    .tip = やり直す：{ $step }
    .none = やり直せるものはありません。
    .keys = { $redo } または { $also }
world_trim-undone = 元に戻しました：{ $step }
world_trim-redone = やり直しました：{ $step }
world_trim-undo-trimmed = 刈り込みはもうワールドに書きこまれています。「{ history-title }」で元に戻せます。
# A step; $n: the chunks it changed.
world_trim-step-keep = { $n }チャンクを「{ world_trim-tool-keep }」
world_trim-step-cut = { $n }チャンクを「{ world_trim-tool-cut }」
world_trim-step-erase = { $n }チャンクを「{ world_trim-tool-erase }」
world_trim-step-rules = { $n }チャンクを「{ world_trim-card-rules }」
world_trim-step-clear = 「{ world_trim-hand-clear }」
world_trim-step-spare = { $n }チャンクを「{ world_trim-spare }」
# $way: the way's name (world_trim-way-*).
world_trim-step-way = 「{ $way }」
world_trim-step-tune = 「{ world_trim-tune }」の変更
world_trim-key-stays = 残る
world_trim-key-goes = なくなる
world_trim-key-guarded = 残す：近くに大事なもの
world_trim-key-pinned = 手で固定
world_trim-key-picked = 手で取りのぞく
world_trim-key-important = 手で取りのぞく：大事なものがある
world_trim-plan-chunks = { $all }チャンクのうち { $n }チャンクがなくなります
world_trim-plan-size = ワールドの地形が { $size } 小さくなります
world_trim-plan-backup = 古いファイルはまずバックアップに入るので、刈り込みは元に戻せます。
world_trim-plan-unreadable = 読めなかったチャンク：{ $n }。これらにはさわりません。
world_trim-warn = 手でえらんだ場所に大事なものがあります
world_trim-warn-time = プレイヤーがそこにいた時間：最大 { $time }
world_trim-warn-mark = 近くに：{ $what }
world_trim-warn-near = 近くに大事なものがあります
world_trim-warn-finds = そこにあるもの：{ $what }
world_trim-spare = 大事なものは残す
    .tip = 大事なものがある場所から「{ world_trim-tool-cut }」の印を消します。そこは残ります。
world_trim-show = 表示
    .tip = この場所をマップで見る
world_trim-spared = 大事なものがある { $n }チャンクを残します
world_trim-shown = 大事なものがある場所：{ $n }チャンク
world_trim-trimming = 刈り込み中：{ $all } のうち { $done }
world_trim-go = 刈り込む…
    .reading = まずワールドを最後まで読む必要があります
    .none = 取りのぞくものがありません：つまみを動かすか、手で場所をえらんでください
    .game = 先にゲームを閉じてください
    .elsewhere = このワールドは別のゲームのフォルダーにあります。Modivi でそのゲームをえらぶと刈り込めます
world_trim-game-open = ゲームが開いています。閉じてからもう一度ためしてください。
world_trim-done = { $n }チャンクを取りのぞき、ワールドの地形が { $size } 小さくなりました
world_trim-skipped = そのままにしたファイル：{ $n }。
world_trim-stopped = ゲームが開いているため刈り込みを止めました。残りのファイルはそのままです。

## The question before trimming
world_trim-ask = 「{ $name }」を刈り込みますか？
world_trim-ask-what = 「{ $place }」で { $n }チャンクがなくなります。ワールドの地形は { $size } 小さくなります。
world_trim-ask-all = すべてのディメンションを刈り込みます。保護したチャンクはすべてのディメンションで残ります。手動での削除指定はここだけで有効です。
world_trim-ask-again = だれかがまたその場所へ行くと、ゲームがプレイヤーが来る前の姿でつくり直します。建物や跡はありません。
world_trim-ask-backup = 古いファイルはバックアップに入ります。ディスクの空きは、このバックアップを「{ history-title }」か「ディスクの空き」で消したときに増えます。
world_trim-ask-undo = 「{ history-title }」で元に戻せます。このワールドでまた遊ぶ前がおすすめです。元に戻すと、ワールドのこの部分がいまの姿のまま丸ごと戻ります。
world_trim-ask-go = 刈り込む
world_trim-ask-wait = 数秒待って、なくなるものをもう一度見てください

world_trim-close = 今のリージョンを保存したら刈り込みを止めて Modivi を閉じますか？変更は「{ history-title }」で元に戻せます。
world_trim-discard = 閉じるとすべてのディメンションの刈り込み用の手動マークが消えます。閉じますか？
world_trim-finishing = 今のリージョンを保存しています…
world_trim-cancelled = 刈り込みを止めました。残りのリージョンは変更していません。
world_trim-busy = 待機中の変更が終わるまでお待ちください。
