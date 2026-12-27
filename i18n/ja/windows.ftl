

windows-undo = 戻す

windows-tick-all = すべて選ぶ

windows-untick-all = すべて外す

windows-toast-done = できました

windows-toast-done-n = { $n }個の変更ができました

windows-toast-failed = { $line }（変更は全部で{ $n }個）
# After a change the game has a problem it had not before. $what: what was done (“Updated: Sodium”); $problem: the problem, a sentence. The problem goes on a line of its own.
windows-toast-trouble = { $what }
    新しい問題が出ました。{ $problem }
# The same with several new problems. $n: how many; $problem: the first.
windows-toast-troubles = { $what }
    新しい問題：{ $n }件。最初の問題：{ $problem }

windows-toast-cancel = 取り消す

windows-toast-undo-tip = 元に戻します。ファイルはバックアップにあります。

windows-toast-hide = 隠す

windows-undo-title = 元に戻しますか？

windows-undo-toast-note = この変更のあとに増えたものは、消えません。バックアップに入ります。

windows-news = 新しくなること：
windows-news-of = 新しいところ：{ $name }
windows-news-fold = 新しいところ

windows-careful = 注意

windows-kept = そのままにするもの（{ $n }）

windows-close-launcher = その前に、ゲームとMinecraftランチャーを閉じてください。

windows-close-game = ゲームが今開いています。ゲームを閉じたら、すべて入ります。うまくいかなくても、「{ history-title }」ですべて元に戻せます。
windows-back-anytime = うまくいかなくても、「{ history-title }」ですべて元に戻せます。
windows-close-server = その前に、サーバーを止めてください。うまくいかなくても、このサーバーの「{ history-title }」ですべて元に戻せます。

windows-ok-count = { $ok } ({ $n })

windows-strange = ModrinthのものではないModを入れますか？
    .ok = 入れる
    .wait = 数秒待って、ここに書いてあることを読んでください
    .text = Modはプログラムです。ゲームの中で、パソコンでふつうのプログラムができることは何でもできます。次のファイルはModrinthのものではなく、Modiviには比べるものがありません：
    .trust = 渡してくれた人を信用できるときだけ、入れてください。
    .antivirus = 入れる前に、ウイルス対策ソフトがファイルを1つずつ調べます。
    .antivirus-off = ウイルス対策ソフトが切れているか、ないので、ファイルを調べられません。
    .antivirus-none = このパソコンでは、Modiviはウイルス対策ソフトでファイルを調べられません。

windows-danger = ウイルス対策ソフトが危ないModを見つけました
    .text = ウイルス対策ソフトがModrinthのものではないModを調べて、危ないものを見つけました。Modiviは入れませんでした：
    .advice = このファイルをくれた人からは、もうファイルをもらわないほうがいいです。このファイルも自分では開かないでください。
    .ok = わかりました

windows-viewer-count = { $n } / { $all }

windows-viewer-next = 次へ
windows-toast-in = { $what }（「{ $game }」）

windows-way-own = 別の起動構成として
    .tip = 専用フォルダー：Mod・設定・ワールドも専用です。今のゲームは変わりません。
windows-way-add = 自分のModに追加
    .tip = ModパックのModが「{ $game }」の自分のModに加わります。今のModは残ります。
windows-way-advice = おすすめ
windows-way-name = 名前
windows-way-folder = フォルダー
windows-way-other-folder = 別のフォルダー…
windows-way-mine = 自分のゲーム設定を引き継ぐ：操作、言語、サウンド、サーバー一覧
windows-way-will = こうなります
windows-way-will-install = Minecraftランチャーに、専用のゲームフォルダーを持つ起動構成「{ $name }」ができます。
windows-way-will-plain = ゲーム本体は最初の起動時にランチャーがダウンロードします。
windows-way-will-loader = ModiviがそこにMinecraft { $mc }用の{ $loader } { $version }を入れます。ゲーム本体は最初の起動時にランチャーがダウンロードします。
windows-way-will-files = Modパックのファイル{ $n }個がフォルダーに入ります。
windows-way-will-remove = この起動構成は「{ games-title }」でまるごと片付けられます。何も消えず、フォルダーはバックアップに移ります。
windows-way-line = •  { $line }
windows-way-what = 取り込むもの：{ $total }個中{ $n }個
windows-way-launcher = Minecraftランチャーが開いていたら閉じてください。起動構成の一覧を上書きします。
windows-way-ok = 起動構成を作る
windows-toast-show = 表示
windows-way-where = どこで遊ぶか
windows-way-official = { games-official }
windows-way-will-modrinth = Modrinth Appはまだこのゲームを入れていないため、Modrinth App自身がModパックを開き、ゲームを入れてすぐにインスタンスを作ります。
windows-way-will-theirs = Modとゲーム本体は{ $launcher }がダウンロードします。新しいものは、Modiviに戻ると「{ games-title }」に出ます。片付けは{ $launcher }自身で行います。
windows-way-open = { $launcher }で開く
windows-way-opened = { $launcher }をModパックと一緒に開いています
windows-way-not-opened = うまくいきませんでした：{ $launcher }を開けませんでした
windows-way-will-install-in = { $launcher }にインスタンス「{ $name }」ができます。
windows-way-will-their-loader = Minecraft { $mc }用の{ $loader } { $version }とゲーム本体は、最初の起動時に{ $launcher }がダウンロードします。
windows-way-will-their-plain = ゲーム本体は最初の起動時に{ $launcher }がダウンロードします。
windows-way-will-remove-in = このインスタンスは{ $launcher }自身で片付けられます。
windows-way-close = { $launcher }が開いていたら閉じてください。Modiviが新しいインスタンスを一覧に書き込みます。
windows-way-will-their-ready = { $launcher }には{ $loader } { $version }入りのMinecraft { $mc }がもうあります。インスタンスはすぐに遊べます。

windows-way-archive = ランチャーはModrinth以外のModも含めてアーカイブ全体を開きます。Modiviはウイルス検査を行いません。信頼できるModパックだけを開いてください。
