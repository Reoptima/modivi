copies_move-title = 先にワールドをコピーします
copies_move-about = { $mc }で開いたワールドは、{ $from }ではもうちゃんと開けません。コピーがあれば、今の姿に戻せます。
copies_move-reading = ワールドとコピーを調べています…
copies_move-more = あと{ $n }個を表示
copies_move-room = コピーは最大で{ $need }使います。ディスクの空きは{ $free }です
copies_move-there = コピーはもうあります（{ $when }）
copies_move-short = { $lack }足りません。なくなってもかまわないワールドのチェックを外すか、空きを作ってください。

copies_move-undo = { $mc }に切り替える前に戻しますか？
copies_move-undo-as = { $days ->
        [0] Mod、ローダー、ランチャーの起動構成は今日{ $time }の状態に戻ります。
        [1] Mod、ローダー、ランチャーの起動構成はきのう{ $time }の状態に戻ります。
       *[other] Mod、ローダー、ランチャーの起動構成は{ $when }の状態に戻ります。
    }
copies_move-back-title = ワールドもコピーから戻す
copies_move-back-about = これらのワールドはもう{ $mc }で開いたので、前のゲームではちゃんと開けません。切り替える前にコピーを作ってあります。
copies_move-of = { $when }のコピー
copies_move-back-short = { $lack }足りません。どれかのワールドのチェックを外すか、空きを作ってください。
copies_move-back-lost = 切り替えたあとにしたことは、チェックしたワールドからなくなります。
copies_move-back-kept = 今のワールドはバックアップに入ります。これも「{ history-title }」で戻せます。
# Its copy, made before the move, is deleted.
copies_move-back-gone = ワールド「{ $world }」は今のままになります。切り替える前に作ったコピーがもうありません。
copies_move-back-alone = このやり方では、{ $mc }への切り替えを戻しても、ワールドはコピーから戻りません。ワールドも戻すには、その切り替えだけを別に戻してください。

copies_move-not = { $mc }への切り替えは始まっていません
copies_move-not-copied = ワールド「{ $world }」をコピーできませんでした
copies_move-not-changed = 何も変わっていません。ゲームもModもワールドも前のままです。
copies_move-not-ready = { $n ->
       *[other] ワールド{ $names }のコピーはできています。もう一度は作りません。
    }
copies_move-not-again = もう一度やってみる
copies_move-not-leave = 切り替えない

copies_move-one = 先にワールドをコピーします
copies_move-mod-about = { $n ->
        [1] 気が変わったら、コピーからワールドを今の状態に戻せます。
       *[other] 気が変わったら、コピーからどのワールドも今の状態に戻せます。
    }
copies_move-mod-back = { $n ->
        [1] これらのワールドでは、もうこのModなしで遊んでいます。コピーにはこのModがあったときの状態が残っています。
       *[other] これらのワールドでは、もうこれらのModなしで遊んでいます。コピーにはこれらのModがあったときの状態が残っています。
    }
copies_move-mod-lost = そのあとにしたことは、チェックしたワールドからなくなります。
copies_move-mod-gone = ワールド「{ $world }」は今のままになります。コピーがもうありません。
copies_move-mod-alone = このやり方ではワールドはコピーから戻りません。ワールドも戻すには、外したModだけを別に戻してください。
copies_move-mod-not = { $n ->
        [1] Modは元のままです
       *[other] Modはどれも元のままです
    }
copies_move-mod-leave = そのままにする
copies_move-one-room = コピーは最大で{ $need }使います。ディスクの空きは{ $free }です
