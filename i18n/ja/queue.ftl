queue-more = 詳しく
queue-go-on = 再開
    .tip = 残りをやって、途中のダウンロードは止まったところから続けます。
queue-pause-tip = 作業を止めます。ダウンロードしたぶんは残り、いつでも再開できます。止まったところから続けます。
queue-line-reading = ゲームを確認中…
queue-line-pack = Modパックの中を見ています…
queue-line-getting = { $first } をダウンロード中 · { $mb }
queue-line-getting-two = { $first } と { $second } をダウンロード中 · { $mb }
queue-line-getting-more = { $first } ほか { $n } 個をダウンロード中 · { $mb }
queue-line-mb = { $got } / { $size }
queue-line-parts = 小分け
    .tip = 「{ setup-parts }」がオンです。ここではダウンロードが止まっていたので、ファイルを小分けにして受け取っています。遅くなりますが、ちゃんと届きます。「{ setup-title }」でオフにできます。
queue-line-doing = { $task }…
queue-line-checking = 結果を確認中…
queue-line-pausing = 一時停止しています…
queue-line-paused = 一時停止中：{ $task }
queue-line-paused-mb = 一時停止中：{ $task } · { $mb }
queue-line-game = ゲームを閉じると続けます: { $task }
queue-line-launcher = Minecraftランチャーを閉じると続けます: { $task }
queue-line-offline = インターネットが切れました。つながったら自動で続けます
queue-line-more = あと { $n } 件がキューに
queue-line-play = そのあとゲームを開きます
queue-line-done = 完了: { $task }
queue-line-failed = うまくいかなかったもの: { $n } / { $total }
queue-line-decide = { $n ->
    [1] 1 件があなたの判断を待っています
   *[other] あなたの判断待ち: { $n } 件
}
queue-title = 進み具合
queue-decide = 判断が必要
queue-now = 今: { $task }
queue-now-paused = 一時停止中：{ $task }
queue-cancel-rest = 残りをやめる
    .tip = もう入ったものはそのまま残り、残りはやりません。「{ history-title }」で元に戻せます。
queue-next = 次
queue-done = 完了
queue-remove = キューから削除
queue-button-named = { $button }：「{ $task }」
queue-parts = 小分けでダウンロード
queue-pace-finding = このネットワークに合う分け方の大きさを探しています。
queue-pace-small = このネットワークは長いダウンロードを途中で止めるので、ファイルを小さく分けて受け取っています。遅くなりますが、ちゃんと届きます。
queue-pace-few = 一度にたくさん受け取ると遅くなるネットワークなので、同時に受け取る数を減らしています。遅くなりますが、ちゃんと届きます。
queue-pace-usual = ネットワークはふつうに動いています。大きく分けて受け取っているので、速さもふつうです。
queue-undo = 元に戻す
queue-space = ディスクの空き
queue-stopped = 止めました
queue-stopped-left = 止めました。残り{ $n }件
queue-in-game = 「{ $game }」
queue-files-wait = ほかに { $n } 個のファイルが待機中
queue-steps = { $done } / { $total } 完了
queue-old-stay = 新しいバージョンが届くまでは古いものが残るので、ゲームはこれまでどおり動きます。
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = それでも入れる
    .tip = この問題があっても新しいファイルを入れます。あとで元に戻せます。
queue-hint = 続けて入れられます。新しいものはキューに並びます。すべて「{ history-title }」で元に戻せます。
queue-paused-hint = 一時停止しても何もなくなりません。ダウンロードしたぶんは残り、「{ queue-go-on }」で止まったところから続けます。そのあいだも遊べます。古いバージョンはそのままです。
queue-in-queue = キュー待ち
queue-getting-pct = ダウンロード中 { $pct }%
queue-went = 完了
queue-not-got = うまくいきませんでした
queue-close = まだ全部は入っていません
queue-close-state = { $done } / { $total } 完了{ $more ->
    [0] 。
   *[other] 、キューにあと { $more } 件。
}
queue-close-note = 今閉じても、終わったものは残ります。残りは次に Modivi を開いたときに提案します。
queue-close-beside = 新しいゲームのコピーはまだ終わっていません。今閉じると、新しいゲームはできません。あとでもう一度並べて入れてください。前のゲームは変わりません。
queue-close-new = 新しい起動構成はまだランチャーにありません。今閉じると、起動構成はできません。あとでもう一度 Modパックを入れてください。
queue-close-wait = 待つ
queue-close-now = 今すぐ閉じる
queue-left = 前回、ぜんぶは入りませんでした
queue-left-note = 残りの変更は { $n } 件です。今続けて入れられます。
queue-left-go = 残りを入れる
queue-left-no = 入れない
queue-left-unmade = 起動構成「{ $name }」はまだありません。前回、できあがる前に Modivi が閉じられました。
queue-left-make = 入れる
queue-task-in = { $task }（「{ $game }」用）
queue-line-in = { $what }（「{ $game }」用）
queue-line-stopped = 止めました: { $task }
queue-line-server = サーバーを止めると続けます: { $task }

queue-journal-error = 変更は適用されましたが、通常の記録を保存できませんでした。履歴でバックアップを確認してください。

queue-line-copying = ワールド「{ $world }」をコピー中 · { $mb }
queue-line-copying-first = { $task }：「{ $world }」をコピー中 · { $mb }
queue-line-putting = ワールド「{ $world }」をもどしています · { $mb }
queue-copies-first = ローダーとModを変えるのは、すべてのコピーができて確認が終わってからです。
queue-pause-copies = できたコピーは残ります。とちゅうのコピーは最初からやり直します。
queue-copies-beside = 前のゲームは変わりません。コピーを取るだけです。
queue-pause-beside = ここまでのコピーは残りません。あとで最初からコピーし直します。
