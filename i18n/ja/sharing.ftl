sharing-title = Modパックを共有
sharing-about = 自分のModパックをファイル、画像、Wi-Fiで渡す。または、ほかの人のをもらう。

sharing-give = 自分のを渡す

sharing-take = ほかの人のをもらう

sharing-picture = Modパックの画像

sharing-picture-hint = いちばんかんたんな方法です。画像をコピーするので、チャットに貼り付けてください。画像を受け取った人は、それをコピーして、Modiviで「{ sharing-take-paste }」か{ $keys }を押すだけです。画像に入るのは、Modrinthにあるものだけです。

sharing-picture-make = 画像を作る

sharing-wifi = Wi-Fiで、近くのパソコンに

sharing-wifi-hint = 同じWi-Fiにつながっているときに使えます。Modrinthにないものも含めて、すべて送ります。もらう側は「ほかの人のをもらう」の「Wi-Fiで」を開きます。

sharing-wifi-start = Wi-Fiで共有

sharing-file = Modパックのファイル

sharing-file-hint = このファイルを受け取った人は、Modiviの「{ sharing-take }」で選ぶか、ウィンドウにドラッグするだけで、同じMod、リソースパック、シェーダーが手に入ります。PrismやModrinth Appでも開けます。

sharing-save = すべて「ダウンロード」に保存

sharing-pick = 入れるものを選ぶ…
    .tip = 共有したくないものを外したり、必要なものだけを選んだりできます

sharing-list = リストを文字で

sharing-list-hint = 名前とリンクです。チャットに送れます。

sharing-copy = リストをコピー

sharing-copied = リストをコピーしました。チャットに貼り付けてください

sharing-server = サーバー用のMod

sharing-server-hint = サーバーに必要なものだけを、別のフォルダーにまとめます（ミニマップやシェーダーなど、見た目だけのものは入れません）。どのFabricを入れればいいかも書きます。

sharing-server-make = サーバー用のModを作る
sharing-server-own = サーバーはこのパソコンにありますか？「{ own_server-title }」を開いてください
    .tip = そこでは、Modivi自身がサーバーのModとあなたのModを比べて、直します

sharing-server-done = サーバー用のModができました：{ $folder }

sharing-server-failed = うまくいきませんでした。サーバー用のModを作れません：{ $error }

sharing-take-wifi = Wi-Fiで

sharing-take-wifi-hint = Modパックのあるパソコンが近くの同じWi-Fiにあって、もう「Wi-Fiで共有」を押しているときに使えます。

sharing-take-wifi-find = 近くのModパックを探す

sharing-take-picture = 画像で

sharing-take-picture-hint = チャットからModパックの画像をコピーして、「{ sharing-take-paste }」（または{ $keys }）を押してください。ファイルになっている画像は、ボタンで選ぶか、このウィンドウにドラッグしてください。
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = 画像を貼り付ける
    .tip = コピーした画像を{ $keys }と同じように受け取って、このModパックの中身を見せます。
sharing-take-picture-choose = 画像を選ぶ…

sharing-take-file = ファイルで

sharing-take-file-hint = Modパックのファイル（.mrpack）をボタンで選ぶか、このウィンドウにドラッグしてください。まず何が変わるか見せて、そのあとで聞きます。
sharing-take-file-choose = Modパックのファイルを選ぶ…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = ファイルを選ぶウィンドウが「ダウンロード」で開きます。ほかのどのフォルダーからでも選べます。

sharing-pack-saving = Modパックを保存しています…

sharing-pack-saved = Modパックを保存しました：{ $file }

sharing-pack-failed = うまくいきませんでした。Modパックを保存できません：{ $error }

sharing-picture-name = Minecraft { $mc }のModパック

sharing-picture-mods = Mod { $n }個

sharing-picture-packs = リソースパック{ $n }個

sharing-picture-shaders = シェーダー{ $n }個

sharing-picture-how = この画像をコピーして、Modiviで「{ sharing-take-paste }」か{ $keys }を押すと、同じModパックになります。

sharing-picture-left = Modrinthにないので、画像に入りませんでした（{ $n }個）：{ $names }。こういうファイルは、Modパックのファイルでしか渡せません。

sharing-picture-copy = 画像をコピー

sharing-picture-save = 「ダウンロード」に保存

sharing-picture-copied = 画像をコピーしました。チャットに貼り付けてください（{ $keys }）

sharing-picture-saved = 画像を保存しました：{ $file }

sharing-picture-save-failed = うまくいきませんでした。画像を保存できません：{ $error }

sharing-picture-too-big = うまくいきませんでした。ファイルが多すぎて、1枚の画像に入りません。Modパックのファイルを保存してください。

sharing-picture-empty = うまくいきませんでした。選んだファイルが、どれもModrinthにありません。

sharing-give-title = Wi-Fiで共有中

sharing-give-code = Modパックのコード

sharing-give-how = ほかのパソコンでModiviを開き、「{ main-nav-more }」、「{ sharing-title }」、「{ sharing-take }」のタブ、「{ sharing-take-wifi }」と進んでください。そこに、コード{ $code }のこのModパックがあります。

sharing-give-waiting = 誰かがModパックを受け取るのを待っています…

sharing-give-served = 渡したファイル：{ $n }個（{ $size }）

sharing-give-firewall = { $os ->
    [windows] Windowsが、Modiviにネットワークを使わせるか聞いてくることがあります。「{ $allow }」を押してください。そうしないと、ほかのパソコンから見えません。
    [macos] macOSが、Modiviに外からの接続を受けさせるか聞いてくることがあります。許可してください。そうしないと、ほかのパソコンから見えません。
   *[other] このパソコンでファイアウォールがオンなら、Modiviへの外からの接続を許可してください。そうしないと、ほかのパソコンから見えません。
}
sharing-allow-access = アクセスを許可する
sharing-cancel = キャンセル

sharing-give-trouble = ほかのパソコンから見えない？

sharing-give-trouble-text = { $os ->
    [windows] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。Windowsがネットワークのことを聞いてきて「{ $cancel }」を押していたら、Windowsの設定でModiviにネットワークを許可してください。一覧からModiviを探して、チェックを両方入れます。これにはこのパソコンの管理者の権限が必要です。
    [macos] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。macOSがネットワークのことを聞いてきて接続を拒否していたら、macOSのファイアウォールの設定でModiviへの接続を許可してください。これにはこのパソコンの管理者の権限が必要です。
   *[other] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。このパソコンでファイアウォール（ufwやfirewalldなど）がオンなら、Modiviへの外からの接続を許可してください。
}

sharing-give-settings = Windowsの設定を開く

sharing-give-stopped = Wi-Fiでの共有をやめました。15分のあいだ、誰もModパックをもらいませんでした。

sharing-give-failed = うまくいきませんでした。Wi-Fiでの共有を始められません：{ $error }

sharing-give-resume-title = Wi-FiでModパックを共有していました

sharing-give-resume = 共有しているあいだにModiviが閉じました。最後までもらえるように、もう一度共有しますか？

sharing-give-resume-ok = もう一度共有

sharing-give-resume-no = しない

sharing-take-title = 近くのModパック

sharing-take-looking = あなたのWi-FiでModパックを探しています…

sharing-take-none = まだ誰もいません。確かめてください：

sharing-take-none-shared = ほかのパソコンで「Wi-Fiで共有」を押して、コードが見えていますか。

sharing-take-none-network = 同じWi-Fiで、ゲスト用のネットワークではありませんか。

sharing-take-none-allowed = そちらで、Modiviにネットワークを使わせるか聞かれたら、許可する必要があります。

sharing-take-found = そのパソコンの画面のコードと比べて、「もらう」を押してください。

sharing-take-other-game = このModパックはMinecraft { $theirs }用ですが、あなたのは{ $mine }です。

sharing-take-get = もらう

sharing-take-failed = うまくいきませんでした。Modパックをもらえません：{ $why }

sharing-take-unreachable = そのパソコンから応答がありません。共有のウィンドウが閉じられたのかもしれません。もう一度試してください。

sharing-take-cut = 接続が切れました。もう一度試してください。

sharing-take-too-big = Modパックが大きすぎます

sharing-take-listing = リストを受け取っています…

sharing-take-unfinished = 途中です：Wi-FiでもらっているModパック、受け取ったファイル{ $done } / { $total }。

sharing-take-wrong = ファイル「{ $file }」が、リストのとおりに届きませんでした

sharing-get-from-friend = ファイルはほかのパソコンから直接届きます。インターネットはいりません。

sharing-get-title = Wi-FiでModパックをもらっています

sharing-get-step-list = リスト

sharing-get-step-files = ファイル

sharing-get-step-put = インストール

sharing-get-step-check = チェック
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }：完了
sharing-get-step-now = { $step }：今ここ

sharing-get-files = 受け取ったファイル：{ $done } / { $total }（{ $size } / { $all }）

sharing-get-now = 今：{ $file }

sharing-get-waiting = 今はそのパソコンが見えません。もう一度Wi-Fiで共有されるのを待っています。受け取ったものはそのまま残ります。

sharing-get-later = このウィンドウも、Modiviも閉じてかまいません。次は同じところから続けます。

sharing-get-paused = 途中です：受け取ったファイル{ $done } / { $total }。続けますか？ そのパソコンで、もう一度Wi-Fiで共有する必要があります。

sharing-get-putting = ファイルを入れています…

sharing-get-done = できました！ ファイルはすべて入っています：{ $n }個。

sharing-get-missing = 入っていないファイル：{ $n }個 — { $names }。もう一度試せます。

sharing-get-continue = 続ける

sharing-get-cancel = すべてやめる

sharing-pick-title = Modパックに入れるもの

sharing-pick-hint = 共有したくないものは、チェックを外してください。または「{ windows-untick-all }」を押して、入れたいものだけを選んでも大丈夫です。選んだModが動くのに必要なものは、こちらで入れます。

sharing-pick-find = 探す…

sharing-pick-mods = Mod ({ $n })

sharing-pick-libraries = ライブラリ（{ $n }）

sharing-pick-packs = リソースパック（{ $n }）

sharing-pick-shaders = シェーダー（{ $n }）

sharing-pick-needed = 「{ $name }」に必要

sharing-pick-strange = Modrinthのものではない：チェックなしで届きます

sharing-pick-strange-picture = Modrinthのものではない：画像には入りません

sharing-strangers = Modrinthのものではない：{ $names }。チェックなしで届き、入れるかどうかは受け取った人が決めます。

sharing-pick-save = 「ダウンロード」に保存（{ $n }）

sharing-pick-picture = 画像を作る（{ $n }）

sharing-pick-wifi = Wi-Fiで共有（{ $n }）


sharing-import-failed = うまくいきませんでした。Modパックを開けません：{ $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = このファイルは画像ではないか、開けません

sharing-import = Modパック「{ $name }」を入れますか？
    .ok = 入れる
    .nothing = 入れるものはありません。このModパックのものは、もうすべてあります。
    .pick = 入れるものにチェックをつけてください。ModパックにないあなたのModは、そのまま残ります。

sharing-world-card-hint = 1つのファイル：あなたのワールドと、そこで使っていたMod。

sharing-world-card-button = ワールドを選ぶ

sharing-world-take = Mod入りのワールド

sharing-world-take-hint = ワールドのファイル（.mrpackまたは .zip）をボタンで選ぶか、このウィンドウにドラッグしてください。ワールドは「シングルプレイ」のあなたのワールドの横に出ます。あなたのワールドはそのままです。
sharing-world-take-choose = ワールドのファイルを選ぶ…

sharing-world-import = ワールド「{ $world }」をModと一緒に入れますか？
    .alone = ワールド「{ $world }」を入れますか？

sharing-way-why-game = このModパックは「{ $theirs }」用で、今のは「{ $mine }」です。そのため別の起動構成にします。今のゲームとワールドは変わりません。
sharing-way-why-mods = 「{ $game }」にはもう自分のModがあり、Modパックはそれなしで作られています。そのため別の起動構成にします。
sharing-way-name = { $name } { $mc }
sharing-way-pick = 新しい起動構成のフォルダーを作る場所

sharing-get-blocked = ウイルス対策でブロックされたファイルは{ $n }件です。再取得しません。

sharing-changed-pack = Modパックが変更された場合は受け取りを中止し、選び直してください。
