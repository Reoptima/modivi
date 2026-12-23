

windows-undo = もどす

windows-tick-all = ぜんぶ選ぶ

windows-untick-all = ぜんぶ外す

windows-toast-done = できました

windows-toast-done-n = { $n }個の変更ができました

windows-toast-failed = { $line }（変更は全部で{ $n }個）

windows-toast-cancel = 取り消す

windows-toast-undo-tip = 元にもどします。ファイルはバックアップにあります

windows-toast-hide = かくす

windows-undo-title = 元にもどしますか？

windows-undo-toast-note = この変更のあとに増えたものは、消えません。バックアップに入ります。

windows-news = 新しくなること：
windows-news-of = 新しいところ：{ $name }
windows-news-fold = 新しいところ

windows-careful = 注意

windows-peek-waiting = アップデートのあとにこわれるものがないか、チェックしています…

windows-peek-failed = こわれるものがあるかどうか、チェックできませんでした：{ $error }

windows-peek-fine = チェックしました。Modたちが自分で書いていることを見るかぎり、アップデートしてもこわれるものはありません。

windows-peek-breaks = 新しいバージョンにそう書いてあります。今入っているものと合わせると、ゲームが始まりません。

windows-peek-after = アップデートのあと：{ $problem }

windows-peek-update-too = 「{ $name }」もいっしょにアップデートする

windows-peek-hold = 「{ $name }」はまだアップデートしない
    .tip = チェックをはずします。ほかのModの合うバージョンが出たら、あとでアップデートできます

windows-peek-unread = 新しいバージョンのうち、読めなかったものがあります：{ $errors }

windows-kept = そのままにするもの（{ $n }）

windows-close-launcher = その前に、ゲームとMinecraftランチャーをとじてください。

windows-close-game = ゲームが今開いています。ゲームをとじたら、ぜんぶ入ります。うまくいかなくても、「{ history-title }」でぜんぶ元にもどせます。
windows-back-anytime = うまくいかなくても、「{ history-title }」でぜんぶ元にもどせます。
windows-close-server = その前に、サーバーを止めてください。うまくいかなくても、このサーバーの「{ history-title }」でぜんぶ元にもどせます。

windows-ok-count = { $ok } ({ $n })

windows-strange = ModrinthのものではないModを入れますか？
    .ok = 入れる
    .wait = 数秒待って、ここに書いてあることを読んでください
    .text = Modはプログラムです。ゲームの中で、パソコンでふつうのプログラムができることは何でもできます。次のファイルはModrinthのものではなく、Modiviにはくらべるものがありません：
    .trust = 渡してくれた人を信用できるときだけ、入れてください。
    .antivirus = 入れる前に、ウイルス対策ソフトがファイルを1つずつしらべます。
    .antivirus-off = ウイルス対策ソフトが切れているか、ないので、ファイルをしらべられません。
    .antivirus-none = このパソコンでは、Modiviはウイルス対策ソフトでファイルをしらべられません。

windows-danger = ウイルス対策ソフトが危ないModを見つけました
    .text = ウイルス対策ソフトがModrinthのものではないModをしらべて、危ないものを見つけました。Modiviは入れませんでした：
    .advice = このファイルをくれた人からは、もうファイルをもらわないほうがいいです。このファイルも自分では開かないでください。
    .ok = わかりました

windows-viewer-count = { $n } / { $all }

windows-viewer-next = 次へ
windows-toast-in = { $what }（「{ $game }」）

windows-way-own = 別の起動構成として
    .tip = 専用フォルダー：Mod・設定・ワールドも専用です。今のゲームは変わりません。
windows-way-add = 自分の Mod に追加
    .tip = パックの Mod が「{ $game }」の自分の Mod に加わります。今の Mod は残ります。
windows-way-advice = おすすめ
windows-way-name = 名前
windows-way-folder = フォルダー
windows-way-other-folder = 別のフォルダー…
windows-way-mine = 自分のゲーム設定を引き継ぐ：操作、言語、サウンド、サーバー一覧
windows-way-will = こうなります
windows-way-will-install = Minecraft ランチャーに、専用のゲームフォルダーを持つ起動構成「{ $name }」ができます。
windows-way-will-plain = ゲーム本体は最初の起動時にランチャーがダウンロードします。
windows-way-will-loader = Modivi がそこに Minecraft { $mc } 用の { $loader } { $version } を入れます。ゲーム本体は最初の起動時にランチャーがダウンロードします。
windows-way-will-files = パックのファイル { $n } 個がフォルダーに入ります。
windows-way-will-remove = この起動構成は「{ games-title }」でまるごと片付けられます。何も消えず、フォルダーはバックアップに移ります。
windows-way-line = •  { $line }
windows-way-what = 取り込むもの：{ $total } 個中 { $n } 個
windows-way-launcher = Minecraft ランチャーが開いていたら閉じてください。起動構成の一覧を上書きします。
windows-way-ok = 起動構成を作る
windows-toast-show = 表示
windows-way-where = どこで遊ぶか
windows-way-official = { games-official }
windows-way-will-modrinth = Modrinth App はまだこのゲームを入れていないため、Modrinth App 自身がパックを開き、ゲームを入れてすぐに起動構成を作ります。
windows-way-will-theirs = Mod とゲーム本体は { $launcher } がダウンロードします。新しいものは、Modivi にもどると「{ games-title }」に出ます。片付けは { $launcher } 自身で行います。
windows-way-open = { $launcher } で開く
windows-way-opened = { $launcher } をパックと一緒に開いています
windows-way-not-opened = { $launcher } を開けませんでした
windows-way-will-install-in = { $launcher } に起動構成「{ $name }」ができます。
windows-way-will-their-loader = Minecraft { $mc } 用の { $loader } { $version } とゲーム本体は、最初の起動時に { $launcher } がダウンロードします。
windows-way-will-their-plain = ゲーム本体は最初の起動時に { $launcher } がダウンロードします。
windows-way-will-remove-in = この起動構成は { $launcher } 自身で片付けられます。
windows-way-close = { $launcher } が開いていたら閉じてください。Modivi が新しい起動構成を一覧に書き込みます。
windows-way-will-their-ready = { $launcher } には { $loader } { $version } 入りの Minecraft { $mc } がもうあります。起動構成はすぐに遊べます。

windows-way-archive = ランチャーは Modrinth 以外の Mod も含めてアーカイブ全体を開きます。Modivi はウイルス検査を行いません。信頼できるパックだけを開いてください。

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [公開：{ $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [公開：{ $ago }](term-fresh)。ただし「{ $name }」に必要です
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] どのアップデートも公開から1日たっていないので、チェックを外してあります。明日まで待つか、必要なものにチェックを入れてください。
       *[no] { $n }個のアップデートは公開から1日たっていないので、チェックを外してあります。今必要なら、自分でチェックを入れてください。
    }
