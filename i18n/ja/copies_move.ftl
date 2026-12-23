copies_move-title = 先にワールドをコピーします
copies_move-about = { $mc } で開いたワールドは、{ $from } ではもうちゃんと開けません。コピーがあれば、いまの姿にもどせます。
copies_move-reading = ワールドとコピーを調べています…
copies_move-more = あと { $n } 個を表示
copies_move-room = コピーは最大で { $need } 使います。ディスクの空きは { $free } です
copies_move-there = コピーはもうあります（{ $when }）
copies_move-short = { $lack } 足りません。なくなってもかまわないワールドのチェックをはずすか、空きを作ってください。

copies_move-undo = { $mc } に切りかえる前にもどしますか？
copies_move-undo-as = { $days ->
        [0] Mod、ローダー、ランチャーの起動構成は今日 { $time } の状態にもどります。
        [1] Mod、ローダー、ランチャーの起動構成はきのう { $time } の状態にもどります。
       *[other] Mod、ローダー、ランチャーの起動構成は{ $when } の状態にもどります。
    }
copies_move-back-title = ワールドもコピーからもどす
copies_move-back-about = これらのワールドはもう { $mc } で開いたので、前のゲームではちゃんと開けません。切りかえる前にコピーを作ってあります。
copies_move-of = { $when } のコピー
copies_move-back-short = { $lack } 足りません。どれかのワールドのチェックをはずすか、空きを作ってください。
copies_move-back-lost = 切りかえたあとにチェックしたワールドでしたことは、なくなります。
copies_move-back-kept = いまのワールドはバックアップに入ります。これも「{ history-title }」でもどせます。
# Its copy, made before the move, is deleted.
copies_move-back-gone = ワールド「{ $world }」はいまのままになります。切りかえる前に作ったコピーがもうありません。
copies_move-back-alone = このやり方では、{ $mc } への切りかえをもどしても、ワールドはコピーからもどりません。ワールドももどすには、その切りかえだけを別にもどしてください。

copies_move-not = { $mc } への切りかえは始まっていません
copies_move-not-copied = ワールド「{ $world }」をコピーできませんでした
copies_move-not-changed = 何も変わっていません。ゲームもModもワールドも前のままです。
copies_move-not-ready = { $n ->
       *[other] ワールド{ $names }のコピーはできています。もう一度は作りません。
    }
copies_move-not-again = もう一度やってみる
copies_move-not-leave = 切りかえない
