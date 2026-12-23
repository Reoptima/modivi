# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = このワールドは別のゲームのフォルダーにあります。Modivi でそのゲームをえらぶと、ここにコピーが出ます。

## A copy made now
copies_view-make = いまワールドをコピーする
# "backups": the folder's own name, as it is.
copies_view-make-where = コピーは「backups」フォルダーの中の1つのファイルです。ゲームも自分のコピーをそこに入れます。
copies_view-make-game = ゲームが開いています。閉じるとコピーできます。
# $error: why, a small letter first.
copies_view-make-cannot = コピーできません：{ $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = 最大で { $need } 使います。ディスクの空きは { $free } です。
copies_view-make-need = 最大で { $need } 使います。
copies_view-make-go = コピーを作る
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = 空きが足りません。{ $need } 必要ですが、ディスクの空きは { $free } です。あと { $lack } 空けてください。

## While it goes. $got, $all: sizes
copies_view-waits = ほかの作業が終わったら始めます
copies_view-paused = 作業は一時停止中です
copies_view-paused-note = このウィンドウを閉じて、上の「{ queue-go-on }」をおすと始めます。
copies_view-starts = 始めています…
copies_view-waits-game = ゲームを閉じると始めます
copies_view-copying = ワールドをコピーしています：{ $got } / { $all }
copies_view-copying-note = このウィンドウは閉じてもだいじょうぶです。コピーは自動で終わります。まだゲームを開かないでください。開くとコピーが止まります。
copies_view-checking = コピーが完全か確かめています
copies_view-putting = ワールドをもどしています：{ $got } / { $all }
copies_view-putting-note = このウィンドウは閉じてもだいじょうぶです。ワールドは自動でもどります。まだゲームを開かないでください。開くとワールドはいまのままになります。

## The copies there are
copies_view-reading = コピーを探しています…
# A number stands after it.
copies_view-list = このワールドのコピー
copies_view-none = まだありません。ゲームの中で作ったコピーもここに出ます。
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] 今日 { $time }
        [1] きのう { $time }
       *[other] { $when }
    }
copies_view-broken = ファイルがこわれているか、最後まで書かれていません。ここからはもどせません
copies_view-folder = コピーのファイルを見せる
# For a screen reader: which copy the button is of.
copies_view-folder-name = コピーのファイルを見せる：{ $when }
copies_view-back = もどす…
copies_view-back-name = コピーからワールドをもどす：{ $when }
copies_view-drop = コピーを消す
copies_view-drop-name = コピーを消す：{ $when }
copies_view-note = ほかのワールドの分もふくめて、いくつかのコピーをまとめて消すには、全体のリストを使います。
    .link = リストを開く

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = ワールド「{ $world }」をコピーからもどしますか？
copies_view-ask-now = いま
copies_view-ask-then = もどしたあと
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] 最後のプレイ：今日 { $time }
        [1] 最後のプレイ：きのう { $time }
       *[other] 最後のプレイ：{ $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] 今日 { $time } の姿
        [1] きのう { $time } の姿
       *[other] { $when } の姿
    }
copies_view-ask-lost = { $when } よりあとにワールドでしたことは、すべてなくなります。新しい建物、アイテム、見つけた土地などです。
copies_view-ask-same = ワールドはそのときから変わっていません。いまもコピーと同じです。
copies_view-ask-backup = いまのワールドは丸ごとバックアップに入ります。気が変わったら「{ history-title }」でもどせます。
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = ゲームにありません
copies_view-ask-appears = ワールドがゲームのワールド一覧にまた出てきます。気が変わったら「{ history-title }」で取り消せます。
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = コピーは Minecraft { $mc } のもので、いまのゲームは { $now } です。このワールドは { $mc } で開いてください。古いバージョンでは、一部がなくなるか、まったく開けません。
copies_view-ask-older = コピーは Minecraft { $mc } のもので、いまのゲームは { $now } です。ワールドを開くと、ゲームが { $now } 用に作りかえます。コピーそのものは変わりません。
copies_view-ask-stays = コピーはそのまま残り、また使えます。
copies_view-ask-room = ディスクに { $need } 必要です。空きは { $free } です。
copies_view-ask-close = その前にゲームを閉じてください。
copies_view-ask-go = ワールドをもどす
