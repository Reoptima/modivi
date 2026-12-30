main-logo-tip = Modiviは、ラテン語のmodus vivendi（「なかよくやっていく方法」）から。Modどうしがなかよくできるように、という意味です。

main-help-tip = 使い方を見る（短いガイド）

main-lang-tip = ウィンドウの言葉

main-tagline = MinecraftのModとワールドをきちんと整理

main-game = ゲーム
    .none = 見つかりません
    .tip = ModiviがModを確かめる起動構成です。たいてい、最後に遊んだものです。
    .tip-others = どの起動構成を確かめるか：Minecraftランチャーのものか、ほかのランチャーのものか。

main-game-instance = { $name } ({ $launcher })

main-play = プレイ
    .open = ゲームが開いています

main-play-running = ゲームはもう開いています

main-play-lost = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraftランチャー
    }を開きます。でも、{ $place }にはまだ入らないでください。そこでは「{ $name }」を使って遊んでいましたが、今はありません。そのModのものは、すべてなくなってしまいます。直し方は「{ main-nav-home }」のページにあります。

main-play-errors = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraftランチャー
    }を開きます。でもその前に、「自分のゲーム」のページでエラーを{ $n }個直してください。ゲームが始まらないかもしれません。

main-play-ready = { $launcher ->
        [prism] Prism Launcherを開きます。そこでインスタンス「{ $game }」を起動してください
        [modrinth] Modrinth Appを開きます。そこでインスタンス「{ $game }」を起動してください
        [curseforge] CurseForge Appを開きます。そこでインスタンス「{ $game }」を起動してください
        [atlauncher] ATLauncherを開きます。そこでインスタンス「{ $game }」を起動してください
       *[official] Minecraftランチャーを開きます。そこで「プレイ」を押してください
    }

main-launcher-opening = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraftランチャー
    }を開いています…

main-launcher-failed = うまくいきませんでした：{ $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraftランチャー
    }を開けません
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraftランチャー
    }がこのパソコンに見つかりません。自分で開いてください。

main-refresh = もう一度チェック
    .tip = ファイルとアップデートを、もう一度見ます

main-checked = { $n ->
        [0] チェックするものはまだありません
       *[other] { $n }個のファイルを{ $whole }.{ $tenths }秒でチェックしました
    }

main-offline = Modrinthにつながりません。アップデートはチェックしていません
main-offline-down = Modrinthが今動いていません。アップデートはチェックしていません
main-offline-closed = Modrinthがこのネットワークからの接続を受け付けていません。アップデートはチェックしていません
main-offline-busy = Modrinthに1分待つよう言われました。アップデートはチェックしていません
main-offline-old = ModrinthはこのバージョンのModiviにもう応答しません。Modiviをアップデートしてください
main-offline-clock = パソコンの時計がずれているようです。アップデートはチェックしていません
main-offline-swapped = 何かがModrinthとの通信に割り込んでいます（ウイルス対策ソフト、学校や職場のネットワークなど）。アップデートはチェックしていません
main-offline-remembered = Modの表示は、最後にModrinthに確認したとき（{ $ago }）のものです。

main-nav-home = 自分のゲーム

main-nav-build = 自分のMod

main-nav-more = そのほか

main-nav-crashes = クラッシュ

main-nav-catalog = 新しいものを探す

main-running = ゲームが今開いています
    .text = 入れたりアップデートしたりはできます。ゲームを閉じたら、すべて入ります。

main-loading = 入っているものを見ています…

main-loader = { $loader }を{ $version }にアップデートしますか？
    .ok = アップデートする
    .note = { $name }のインストーラーと同じことをします。新しいバージョンを足して、ランチャーの起動構成をそちらに切り替えます。Modはそのままです。
    .note-own = このバージョンのファイルの中で、{ $name }の部分だけを入れ替えます。ほかの部分はそのままです。このバージョンを起動するすべての起動構成で、新しいローダーになります。Modはそのままの場所に残ります。

main-memory = ゲームに{ $gb } GBのメモリを使わせますか？
    .ok = 使わせる
    .note = Minecraftランチャーの起動構成で、メモリだけを変えます（「[JVM引数](term-jvm-args)」の -Xmxのあとの数字）。ほかはそのままです。

main-close-launcher = その前にMinecraftランチャーを閉じてください。そうしないと、ランチャーが自分の設定を書き直してしまうかもしれません。「{ history-title }」ですべて元に戻せます。

main-update-files = { $kind ->
        [mods] { $n }個のModをアップデートしますか？
        [packs] { $n }個のリソースパックをアップデートしますか？
        [shaders] { $n }個のシェーダーをアップデートしますか？
        [datapacks] { $n }個のデータパックをアップデートしますか？
       *[files] { $n }個のファイルをアップデートしますか？
    }
    .ok = アップデート
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = 置き換える前に、ダウンロードしたファイルと有効なModを確認します。新たな競合がある場合や確認を完了できない場合、Modは変更しません。
main-back-files = { $n ->
        [1] 古いバージョンに戻しますか？
       *[other] { $n }個のファイルを古いバージョンに戻しますか？
    }
    .ok = 戻す

main-remove-files = { $n }個のファイルを外しますか？
    .ok = 外す

main-remove-some = 選んだものを外しますか？（{ $n }）

main-off-files = { $n }個のファイルをオフにしますか？
    .ok = それでもオフにする

main-needed-by = 「{ $name }」を使っているModがあります：{ $users }。これがないと、それらは動かなくなります。

main-worlds-risk = 「{ $name }」を使って{ $place }で遊びました。それなしでそこに入ると、そのModのもの（建物、アイテム、生き物）が永久になくなってしまいます。入らなければ、何もなくなりません。Modは戻せます。

main-update-line = { $name }：{ $from }から{ $to }へ
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = { $n }件の変更をしますか？
    .ok = 変更する
main-group-off = Modiviが自分では直せないもの（オフにできます）
main-changes-left = ボタンのない問題があと{ $n }個あります。どうすればいいかは「{ main-nav-home }」の問題に書いてあります。
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = 「{ $name }」を外す（{ $file }）
main-change-off = 「{ $name }」をオフにする
main-change-on = 「{ $name }」をオンにする
# $to: the new version (may end with a mark like " (ベータ)").
main-change-update = 「{ $name }」を{ $to }にアップデート
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = 設定ファイル{ $file }を変更
main-change-other = ほかの修正

main-switch-stopped = Modにはさわっていません。ランチャーは前のバージョンのままです

main-failed-error = うまくいきませんでした：{ $error }

main-check-head = { $folder } · { $game } · { $ms }ミリ秒

main-check-counts = Mod { $mods }、ライブラリ{ $libraries }、リソースパック{ $packs }、シェーダー{ $shaders }、データパック{ $datapacks }、Modrinthにあるもの{ $known }

main-check-offline = Modrinthが使えません：{ $error }

main-check-error = エラー

main-check-warning = 注意

main-check-info = お知らせ

main-check-update = アップデート

main-check-crash = クラッシュ

main-check-page = Modのページ：{ $url }
main-check-site = { $loader }のサイト：{ $url }

main-check-not-in-all = 「すべてアップデート」には入りません

main-check-came-back = 一度なくなって、戻ってきました

main-check-quiet = もう起きていません。そのあと、クラッシュなしで遊んだ回数：{ $n }

main-check-suspects = あやしいもの：{ $names }

main-check-changed = ゲーム{ $game }のあとに変わったもの：{ $list }

main-check-unchanged = ゲーム{ $game }のあとに変わったもの：なし

main-check-button = ボタン

main-task-install = { $name }を入れる
main-task-installs = Modを{ $n }個入れる
main-task-updates = Modを{ $n }個アップデート
main-task-undo = 元に戻す
main-task-changes = 変更{ $n }件
main-why-version = これはゲーム{ $was }用でしたが、今は{ $now }が入っています。Mod一覧を見てください。新しいバージョン用のアップデートが出ています。

main-play-after = 先にキューにあるものを入れてから、ランチャーを自動で開きます。
main-play-after-set = すべて入ったらゲームが自動で開きます。もう一度押すと開きません。
main-game-named = 起動構成：{ $game }
main-why-needed = 「{ $name }」は今、次のModに必要です：{ $users }。それでも外すなら、Mod一覧でもう一度「{ pages-remove }」を押してください。

main-task-new-install = 起動構成「{ $name }」を作る

main-why-copies-before = その前にワールドをコピーできなかったので、その先は何も変えていません。
main-why-undo-before = この前の変更が最後までもどらなかったので、ファイルがまざらないように、残りはさわっていません。戻していないもの：{ $n }個の変更。「{ history-title }」から、もう一度戻せます。

main-task-key = キー割り当てを変更

main-task-distance = 描画距離と演算距離を変更

main-task-move = Minecraft { $mc }への切り替え
main-task-copy-world = ワールド「{ $name }」のコピー
main-task-world-back = コピーから戻すワールド「{ $name }」
main-worlds-stopped = ワールドはコピーから戻していません。先にほかのものをすべて戻す必要があります
