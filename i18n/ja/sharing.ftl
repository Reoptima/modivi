sharing-title = Modパックを共有
sharing-about = 自分のModパックをファイル、画像、Wi-Fiでわたす。または、ほかの人のをもらう。

sharing-give = 自分のをわたす

sharing-take = ほかの人のをもらう

sharing-picture = Modパックの画像

sharing-picture-hint = いちばんかんたんな方法です。画像をコピーするので、チャットにはりつけてください。画像を受け取った人は、それをコピーして、Modiviで「{ sharing-take-paste }」か { $keys } をおすだけです。画像に入るのは、Modrinthにあるものだけです。

sharing-picture-make = 画像をつくる

sharing-wifi = Wi-Fiで、近くのコンピューターに

sharing-wifi-hint = 同じWi-Fiにつながっているときに使えます。Modrinthにないものもふくめて、ぜんぶ送ります。もらう側は「ほかの人のをもらう」の「Wi-Fiで」をひらきます。

sharing-wifi-start = Wi-Fiで共有

sharing-file = Modパックのファイル

sharing-file-hint = このファイルを受け取った人は、Modiviの「{ sharing-take }」でえらぶか、ウィンドウにドラッグするだけで、同じMod、リソースパック、シェーダーが手に入ります。PrismやModrinth Appでも開けます。

sharing-save = ぜんぶ「ダウンロード」に入れる

sharing-pick = 入れるものを選ぶ…
    .tip = 共有したくないものをはずしたり、必要なものだけを選んだりできます

sharing-list = リストを文字で

sharing-list-hint = 名前とリンクです。チャットに送れます。

sharing-copy = リストをコピー

sharing-copied = リストをコピーしました。チャットにはりつけてください

sharing-server = サーバー用のMod

sharing-server-hint = サーバーに必要なものだけを、別のフォルダーにまとめます（ミニマップやシェーダーなど、見た目だけのものは入れません）。どのFabricを入れればいいかも書きます。

sharing-server-make = サーバー用のModを作る
sharing-server-own = サーバーはこのパソコンにありますか？「{ own_server-title }」を開いてください
    .tip = そこでは、Modivi自身がサーバーのModとあなたのModをくらべて、直します

sharing-server-done = サーバー用のModができました：{ $folder }

sharing-server-failed = うまくいきませんでした。サーバー用のModを作れません：{ $error }

sharing-take-wifi = Wi-Fiで

sharing-take-wifi-hint = Modパックのあるコンピューターが近くの同じWi-Fiにあって、もう「Wi-Fiで共有」をおしているときに使えます。

sharing-take-wifi-find = 近くのModパックをさがす

sharing-take-picture = 画像で

sharing-take-picture-hint = チャットからModパックの画像をコピーして、「{ sharing-take-paste }」（または { $keys }）をおしてください。ファイルになっている画像は、ボタンでえらぶか、このウィンドウにドラッグしてください。
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = 画像をはりつける
    .tip = コピーした画像を { $keys } と同じように受けとって、このModパックの中身を見せます。
sharing-take-picture-choose = 画像をえらぶ…

sharing-take-file = ファイルで

sharing-take-file-hint = Modパックのファイル（.mrpack）をボタンでえらぶか、このウィンドウにドラッグしてください。まず何が変わるか見せて、そのあとで聞きます。
sharing-take-file-choose = Modパックのファイルをえらぶ…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = ファイルをえらぶウィンドウが「ダウンロード」で開きます。ほかのどのフォルダーからでもえらべます。

sharing-pack-saving = Modパックを保存しています…

sharing-pack-saved = Modパックを保存しました：{ $file }

sharing-pack-failed = うまくいきませんでした。Modパックを保存できません：{ $error }

sharing-picture-name = Minecraft { $mc } のModパック

sharing-picture-mods = Mod { $n }個

sharing-picture-packs = リソースパック { $n }個

sharing-picture-shaders = シェーダー { $n }個

sharing-picture-how = この画像をコピーして、Modiviで「{ sharing-take-paste }」か { $keys } をおすと、同じModパックになります。

sharing-picture-left = Modrinthにないので、画像に入りませんでした（{ $n }個）: { $names }。こういうファイルは、Modパックのファイルでしかわたせません。

sharing-picture-copy = 画像をコピー

sharing-picture-save = 「ダウンロード」に入れる

sharing-picture-copied = 画像をコピーしました。チャットにはりつけてください（{ $keys }）

sharing-picture-saved = 画像を保存しました：{ $file }

sharing-picture-save-failed = うまくいきませんでした。画像を保存できません：{ $error }

sharing-picture-too-big = うまくいきませんでした。ファイルが多すぎて、1まいの画像に入りません。Modパックのファイルを保存してください。

sharing-picture-empty = うまくいきませんでした。えらんだファイルが、どれもModrinthにありません。

sharing-give-title = Wi-Fiで共有中

sharing-give-code = Modパックのコード

sharing-give-how = ほかのコンピューターで、Modiviの「そのほか」、「Modパックを共有」、「ほかの人のをもらう」のタブ、「Wi-Fiで」をひらきます。そこに、コード { $code } のこのModパックがあります。

sharing-give-waiting = Modパックがもらわれるのを待っています…

sharing-give-served = わたしたファイル：{ $n }個（{ $size }）

sharing-give-firewall = { $os ->
    [windows] Windowsが、Modiviにネットワークを使わせるか聞いてくることがあります。「{ $allow }」をおしてください。そうしないと、ほかのコンピューターから見えません。
    [macos] macOSが、Modiviに外からの接続を受けさせるか聞いてくることがあります。許可してください。そうしないと、ほかのコンピューターから見えません。
   *[other] このコンピューターでファイアウォールがオンなら、Modiviへの外からの接続を許可してください。そうしないと、ほかのコンピューターから見えません。
}
sharing-allow-access = アクセスを許可する
sharing-cancel = キャンセル

sharing-give-trouble = ほかのコンピューターから見えない？

sharing-give-trouble-text = { $os ->
    [windows] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。Windowsがネットワークのことを聞いてきて「{ $cancel }」をおしていたら、Windowsの設定でModiviにネットワークを許可してください。一覧からModiviをさがして、チェックを両方入れます。これにはこのパソコンの管理者の権限が必要です。
    [macos] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。macOSがネットワークのことを聞いてきて接続を拒否していたら、macOSのファイアウォールの設定でModiviへの接続を許可してください。これにはこのパソコンの管理者の権限が必要です。
   *[other] 同じWi-Fiで、ゲスト用のネットワークでないか確かめてください。このパソコンでファイアウォール（ufw や firewalld など）がオンなら、Modiviへの外からの接続を許可してください。
}

sharing-give-settings = Windowsの設定をひらく

sharing-give-stopped = Wi-Fiでの共有をやめました。15分のあいだ、だれもModパックをもらいませんでした。

sharing-give-failed = うまくいきませんでした。Wi-Fiでの共有をはじめられません：{ $error }

sharing-give-resume-title = Wi-FiでModパックを共有していました

sharing-give-resume = 共有しているあいだにModiviがとじました。最後までもらえるように、もう一度共有しますか？

sharing-give-resume-ok = もう一度共有

sharing-give-resume-no = しない

sharing-take-title = 近くのModパック

sharing-take-looking = あなたのWi-FiでModパックをさがしています…

sharing-take-none = まだだれもいません。確かめてください：

sharing-take-none-shared = ほかのコンピューターで「Wi-Fiで共有」をおして、コードが見えていますか。

sharing-take-none-network = 同じWi-Fiで、ゲスト用のネットワークではありませんか。

sharing-take-none-allowed = そちらで、Modiviにネットワークを使わせるか聞かれたら、許可する必要があります。

sharing-take-found = そのコンピューターの画面のコードとくらべて、「もらう」をおしてください。

sharing-take-other-game = このModパックはMinecraft { $theirs } 用ですが、あなたのは { $mine } です。

sharing-take-get = もらう

sharing-take-failed = うまくいきませんでした。Modパックをもらえません：{ $why }

sharing-take-unreachable = そのコンピューターが答えません。共有のウィンドウがとじられたのかもしれません。もう一度ためしてください。

sharing-take-cut = つながりが切れました。もう一度ためしてください。

sharing-take-too-big = Modパックが大きすぎます

sharing-take-listing = リストを受け取っています…

sharing-take-unfinished = とちゅうです：Wi-FiでもらっているModパック、受け取ったファイル { $done } / { $total }。

sharing-take-wrong = ファイル「{ $file }」が、リストのとおりに届きませんでした

sharing-get-from-friend = ファイルはほかのコンピューターから直接届きます。インターネットはいりません。

sharing-get-title = Wi-FiでModパックをもらっています

sharing-get-step-list = リスト

sharing-get-step-files = ファイル

sharing-get-step-put = インストール

sharing-get-step-check = チェック
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }：完了
sharing-get-step-now = { $step }：いまここ

sharing-get-files = 受け取ったファイル：{ $done } / { $total }（{ $size } / { $all }）

sharing-get-now = いま：{ $file }

sharing-get-waiting = いまはそのコンピューターが見えません。もう一度Wi-Fiで共有されるのを待っています。受け取ったものはそのまま残ります。

sharing-get-later = このウィンドウも、Modiviもとじてかまいません。つぎは同じところから続けます。

sharing-get-paused = とちゅうです：受け取ったファイル { $done } / { $total }。続けますか？ そのコンピューターで、もう一度Wi-Fiで共有する必要があります。

sharing-get-putting = ファイルを入れています…

sharing-get-done = できました！ ファイルはぜんぶ入っています：{ $n }個。

sharing-get-missing = 入っていないファイル：{ $n }個 — { $names }。もう一度ためせます。

sharing-get-continue = 続ける

sharing-get-cancel = ぜんぶやめる

sharing-pick-title = Modパックに入れるもの

sharing-pick-hint = 共有したくないものは、チェックをはずしてください。または「ぜんぶ外す」をおして、入れたいものだけを選んでもだいじょうぶです。選んだModが動くのに必要なものは、こちらで入れます。

sharing-pick-find = さがす…

sharing-pick-mods = Mod ({ $n })

sharing-pick-libraries = ライブラリ（{ $n }）

sharing-pick-packs = リソースパック（{ $n }）

sharing-pick-shaders = シェーダー（{ $n }）

sharing-pick-needed = 「{ $name }」に必要

sharing-pick-strange = Modrinthのものではない：チェックなしで届きます

sharing-pick-strange-picture = Modrinthのものではない：画像には入りません

sharing-strangers = Modrinthのものではない：{ $names }。チェックなしで届き、入れるかどうかは受け取った人が決めます。

sharing-pick-save = 「ダウンロード」に入れる（{ $n }）

sharing-pick-picture = 画像をつくる（{ $n }）

sharing-pick-wifi = Wi-Fiで共有（{ $n }）


sharing-import-failed = うまくいきませんでした。Modパックを開けません：{ $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = このファイルは画像ではないか、開けません

sharing-import = Modパック「{ $name }」を入れますか？
    .ok = 入れる
    .nothing = 入れるものはありません。このModパックのものは、もうぜんぶあります。
    .pick = 入れるものにチェックをつけてください。ModパックにないあなたのModは、そのまま残ります。

sharing-world-card-hint = 1つのファイル：あなたのワールドと、そこで使っていたMod。

sharing-world-card-button = ワールドを選ぶ

sharing-world-take = Mod入りのワールド

sharing-world-take-hint = ワールドのファイル（.mrpack または .zip）をボタンでえらぶか、このウィンドウにドラッグしてください。ワールドは「シングルプレイ」のあなたのワールドの横に出ます。あなたのワールドはそのままです。
sharing-world-take-choose = ワールドのファイルをえらぶ…

sharing-world-import = ワールド「{ $world }」をModといっしょに入れますか？
    .alone = ワールド「{ $world }」を入れますか？

sharing-way-why-game = このパックは「{ $theirs }」用で、今のは「{ $mine }」です。そのため別の起動構成にします。今のゲームとワールドは変わりません。
sharing-way-why-mods = 「{ $game }」にはもう自分の Mod があり、パックはそれなしで作られています。そのため別の起動構成にします。
sharing-way-name = { $name } { $mc }
sharing-way-pick = 新しい起動構成のフォルダーを作る場所

sharing-get-blocked = ウイルス対策でブロックされたファイルは { $n } 件です。再取得しません。

sharing-changed-pack = パックが変更された場合は受け取りを中止し、選び直してください。
