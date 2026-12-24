pages-remove = はずす

pages-switch-on = オンにする
    .tip = もう一度オンにします。ファイルはどこにも行っていないので、また使えるようになります。

pages-switch-off = オフにする
    .tip = ファイルを消さずにオフにします。同じスイッチでオンにもどせます。

pages-other-versions = ほかのバージョン

pages-update = アップデート{ $tag }

pages-new-version-tip = 新しいバージョン：{ $version }

pages-try-off-tip = 消さずにオフにします。クラッシュがなくなったら、原因はこれです。ボタンひとつでまたオンにできます

pages-pill-off = オフ

pages-pill-gone = Modrinthから消えた

pages-pill-unknown = Modrinthのではない

pages-opens-in-browser = ブラウザーで開きます

pages-tab-mods = Mod

pages-tab-mods-about = Modは、ゲームに新しいものを足します。Modをおすと、画像と説明のページが開きます。

pages-tab-libraries = ライブラリ

pages-tab-libraries-about = ライブラリは、それ自体は何も足しませんが、ないとほかのModが動きません。

pages-tab-packs = リソースパック

pages-tab-packs-about = 絵や音を変えます。今ゲームで使っているものは、右のスイッチが緑色です。

pages-tab-shaders = シェーダー

pages-tab-shaders-about = きれいな光とかげを作ります（ModのIrisが必要です）。オンにできるのは1つだけです。

pages-tab-datapacks = データパック

pages-tab-datapacks-about = ワールドの中にあって、ワールドごとに別のものです。ゲームの中でオンにします（ワールドを作るときか、/datapack というコマンドで）。

pages-tab-crashes-about = クラッシュのレポートを調べます。何がこわれたか、どのModが関係しているか、何をためせばいいか。同じクラッシュはひとまとめです。

pages-tab-upgrade = ゲームの新バージョン

pages-tab-upgrade-about = Minecraftをアップデートするつもりですか？新しいバージョン用のModがもう出ているか、先に調べられます。準備ができたら、ボタンひとつで切りかえられます。

pages-state-errors = ゲームが始まらないかもしれません

pages-state-errors-text = 問題が{ $n }個見つかりました。{ $how ->
        [all] それぞれの右にボタンがあって、おすと直ります。
        [off] それぞれの右にボタンがあります。Modiviが自分で直せないものは、ボタンでオフにできます。Modはそのまま残り、あとでオンにもどせます。
       *[some] 右にボタンがあるものは、おすと直ります。ほかの問題は、問題の中にどうすればいいか書いてあります。
    }

pages-state-crashed = ゲームが最近クラッシュしました

pages-state-crashed-text = 「クラッシュ」を見てください。何がこわれたか、どのModが関係しているか、何をためせばいいかが書いてあります。

pages-state-warns = 直したほうがいいものがあります

pages-state-warns-text = { $how ->
        [some] ゲームはたぶん始まりますが、直したほうがいいものがあります。
       *[other] ゲームはたぶん始まりますが、直したほうがいいものがあります。下の問題に、それぞれボタンがあります。
    }
pages-off-tip = これはModiviが自分では直せません。Modはオフになり、ファイルはそのまま残ります。「{ main-nav-build }」のスイッチでオンにもどせます。
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = ゲームが見つかりません
pages-state-missing-text = ランチャーで Minecraft のバージョンを選び、一度起動してください。
pages-state-ok = ゲームの準備はOKです

pages-state-ok-text = ゲームは問題なく始まるはずです。
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = ふつうのMinecraftが始まります。Modはフォルダーに残りますが、動きません。
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = こわれたファイルはありません。Minecraft 1.12以前のModに足りないものがあるかはわかりません。Mod自体に書かれていないことがあるからです。

pages-home-play = プレイ

pages-home-play-anyway = それでもプレイ

pages-home-fix-all = ぜんぶ直す
    .tip = 固定した Mod と待機中の変更を除き、できる修正をまとめて行います。
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = 直す

pages-home-crash-look = クラッシュを調べる

pages-home-todo = やること

pages-home-crash = { $when }にゲームがクラッシュしました
    .text = 調べた結果はもうできています。何がこわれたか、何をためせばいいかが分かります。
    .button = 調べる

pages-ups-new = 新しいバージョンが出ました：{ $n }個
    .text = アップデートの前に、ほかのModといっしょに動くものを調べます。
    .button = 調べてアップデート
pages-ups-can = { $kind ->
        [mods] アップデートできるMod：{ $n }個
        [packs] アップデートできるリソースパック：{ $n }個
        [shaders] アップデートできるシェーダー：{ $n }個
        [datapacks] アップデートできるデータパック：{ $n }個
       *[files] アップデートできるファイル：{ $n }個
    }
    .text = { $held ->
        [0] 必ずしなくてもだいじょうぶです。アップデートの前に、何が新しくなるか見せます。
       *[other] ほかに{ $held }個の新しいバージョンは、まだほかのModといっしょに動きません。
    }
    .button = アップデート（{ $n }）
pages-ups-held = まだ合わない新しいバージョン：{ $n }個
    .text = ほかのModといっしょに動きません。新しいものが出たら、また調べます。
    .button = なぜ？
    .tip = どのModがじゃまをしているか、どうすればいいかを見せます
pages-ups-look = 見る
pages-held = 新しいバージョンはまだ合いません
    .tip = バージョン{ $version }は、ほかのModといっしょに動きません。クリックすると理由を見せます
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = アップデート{ $all }個のうち{ $n }個を選びました
    .text = アップデートの前に、何が新しくなるか見せます。
    .button = 選んだものをアップデート（{ $n }）

pages-home-worlds = あなたのワールド
    .about = ワールドごとに、どのModが必要か覚えています
    .folder = ワールドのフォルダー：「{ $folder }」

pages-home-played = 最後のプレイ：{ $when }

pages-home-world-open = 編集 / チェック
pages-home-world-ok = Modはぜんぶそろっています
    .tip = このワールドであそんだときのModが、ぜんぶ入っていてオンになっています。
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Modが必要です
    .tip = Modなしでこのワールドに入らないでください。Modのものは、ぜんぶなくなってしまいます。先に、上でModありのゲームのバージョンをえらんでください。

pages-home-world-lacking = Modが{ $n }個たりません
    .tip = このワールドには、まだ入らないでください。そのModのものは、ぜんぶなくなってしまいます。必要なMod：{ $names }。直すボタンは、上の「やること」にあります。

pages-home-last = { $what }（{ $when }）

pages-home-undo = 元にもどす
    .tip = もとの状態にもどします。その前に、何がもどるか見せます。

pages-home-history = 記録をぜんぶ見る

pages-build-about = { $game }に入っているものぜんぶ

pages-build-add = 新しく追加
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = ファイルからMod…
    .tip = 自分のModを .jar ファイルから入れます。たとえば作者のサイトからダウンロードしたものです。まずチェックして、そのあとで聞きます。ファイルをウィンドウにドラッグしてもかまいません。
pages-build-file-pack = ファイルからリソースパック…
    .tip = .zip ファイルからリソースパックを入れます。たとえば作者のサイトからダウンロードしたものです。元のファイルはそのまま残ります。ファイルをウィンドウにドラッグしてもかまいません。
pages-build-file-shader = ファイルからシェーダー…
    .tip = .zip ファイルからシェーダーを入れます。たとえば作者のサイトからダウンロードしたものです。元のファイルはそのまま残ります。ファイルをウィンドウにドラッグしてもかまいません。

pages-show-updates-n = アップデートあり · { $n }

pages-update-all = ぜんぶアップデート（{ $n }）
    .tip = このタブで有効なファイルを更新します。先に変更点を表示します。

pages-libraries-fold = ライブラリ · { $n }
    .show = 見る
    .hide = かくす

pages-notes = お知らせだけ：さわらなくてだいじょうぶです

pages-notes-hint = はずしたいものにチェックをつけてください。いくつでもまとめて選べます

pages-notes-unused = いらないライブラリ
    .count = いらないライブラリ { $n }個
    .why = ほかのModのためのものですが、今は使っているModがありません。はずしてもだいじょうぶです。

pages-notes-unknown = ModrinthのではないMod
    .count = ModrinthのではないMod { $n }個
    .why = 自分でCurseForgeやGitHubや作った人のサイトからダウンロードしましたか？ それなら問題ありません。思い出せないなら、はずしたほうがいいです。

pages-notes-old = 長いあいだ更新されていないMod
    .count = 長いあいだ更新なし { $n }個
    .why = 動いているあいだは大丈夫です。動かなくなったら、「{ care-similar }」ボタンでかわりをさがせます。

pages-notes-rest = そのほか
    .count = { $alone ->
        [yes] お知らせ { $n }件
       *[no] ほか { $n }件
    }

pages-notes-years = { $years }年以上前

pages-notes-archived = 作者はもう開発していません

pages-notes-folder = 「{ $mods }」フォルダーの中の「{ $folder }」フォルダー
    .why = Modが{ $n }個あります。ゲームは中のフォルダーからはModを読みこみません

pages-notes-loader = { $loader } { $version } が出ました
    .why = 今は { $have } です。{ $how ->
        [launcher] これは{ $launcher }が入れるので、アップデートはインスタンスの設定からできます。
        [own] このゲームのバージョンは手作業で設定されたもののようなので、Modiviは変更しません。インストーラーを使うと、追加されたもののない新しいバージョンがとなりに入ります。
       *[here] {""}
    }アップデートしなくてもだいじょうぶですが、新しいModの中には、これが必要なものがあります

pages-notes-format = { $kind ->
        [data] ワールド「{ $world }」のデータパックです。別のバージョンのゲーム用なので、動かないかもしれません。今はオフです
       *[pack] 別のバージョンのゲーム用です。絵の一部がおかしく見えるかもしれません。今はオフです
    }

pages-notes-over = 「{ $other }」の画像を{ $n }枚置きかえています。これは問題ありません。パックはそういうものです

pages-notes-server = サーバー専用です。ふつうのゲームでは何もしません
pages-notes-clash = 「{ $other }」といっしょだとうまく動かないかもしれません。どちらかを作った人がそう書いています
pages-notes-stray = 「{ $folder }」フォルダーにあります。ゲームには必要ありませんが、じゃまにもなりません
pages-notes-gone = ゲームでオンになっていますが、ファイルがありません。ゲームが起動するときに、リストから自動で外れます

pages-notes-similar-tip = Modのページの、にたModのところを開きます

pages-remove-tip = ファイルは消えません。「{ history-title }」でもどせます

pages-issue-mod-page = Modのサイト

pages-issue-mod-page-tip = Modのファイルに書いてあるサイトを、ブラウザーで開きます：
    { $url }

pages-issue-loader-site = { $loader }のサイト

pages-issue-loader-site-tip = ブラウザーで{ $loader }のサイトを開きます。そこでインストーラーをダウンロードして、実行して、{ $place ->
        [server] { common-install-server }をえらび、このサーバーのフォルダーを指定してください。フォルダーが空でないと言われますが、それで大丈夫です
       *[game] { common-install-client }をえらんでください
    }。Modはそのままの場所に残ります。
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = ブラウザーで{ $loader }のサイトを開きます。そこでインストーラーをダウンロードして、実行してください。新しいバージョンが、ランチャーでこのバージョンのとなりに出ます。Modはそのままの場所に残ります。
    { $url }

pages-search-hint = { $tab ->
    [packs] リソースパックをさがす（{ $keys }）
    [shaders] シェーダーをさがす（{ $keys }）
    [datapacks] データパックをさがす（{ $keys }）
   *[mods] Modをさがす（{ $keys }）
}
pages-found = { $all }件中 { $shown }件を表示
pages-found-layout = { $all }件中 { $shown }件を表示。ちがうキーボード配列になっていたようです。「{ $query }」をさがします。

pages-show-all = すべて

pages-show-updates = アップデートあり

pages-show-off = オフのもの

pages-show-unknown = Modrinthのではないもの

pages-mismatch = 別の Minecraft バージョンが必要な MOD が 1 つあります。
pages-clash = いっしょに動かない MOD が 2 つあります。
pages-separate = 通常の更新です。{ $name } の問題は解消されません。
pages-problems = 問題あり
pages-no-problems = 問題はありません
pages-sort-problems = 問題を先に表示
pages-review = 確認する
pages-later = あとでできること
pages-sort-name = 名前順

pages-sort-newest = 新しい順

pages-sort-biggest = 大きい順
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = 表示のしかた

pages-view-list = ただのリスト

pages-view-series = シリーズと追加Mod

pages-view-authors = 作った人ごと

pages-view-categories = カテゴリーごと

pages-bulk-hint = — チェックをつけると、いくつかをまとめてオン、オフ、アップデートできます

pages-bulk-update = アップデート（{ $n }）

pages-empty-none = { $tab ->
    [packs] リソースパックはまだありません
    [shaders] シェーダーはまだありません
    [datapacks] データパックはまだありません
   *[mods] Modはまだありません
}
pages-empty-find = { $tab ->
    [packs] リソースパックを見つける
    [shaders] シェーダーを見つける
    [datapacks] データパックを見つける
   *[mods] Modを見つける
}
pages-empty-found = { $tab ->
    [packs] 「{ $query }」に合うリソースパックはありません
    [shaders] 「{ $query }」に合うシェーダーはありません
    [datapacks] 「{ $query }」に合うデータパックはありません
   *[mods] 「{ $query }」に合うModはありません
}
    .text = 書き方をたしかめるか、Modrinthで新しいものをさがしてみてください。
pages-empty-found-in = { $tab ->
    [packs] 「{ $filter }」の中に「{ $query }」に合うリソースパックはありません
    [shaders] 「{ $filter }」の中に「{ $query }」に合うシェーダーはありません
    [datapacks] 「{ $filter }」の中に「{ $query }」に合うデータパックはありません
   *[mods] 「{ $filter }」の中に「{ $query }」に合うModはありません
}
pages-empty-show = { $show ->
    [updates] アップデートはありません。ぜんぶ最新です
    [off] オフのものはありません。ぜんぶオンです
   *[unknown] ぜんぶModrinthにあります
}
pages-empty-show-all = ぜんぶ表示
pages-empty-all = { $tab ->
    [packs] すべてのリソースパックからさがす（{ $n }）
    [shaders] すべてのシェーダーからさがす（{ $n }）
    [datapacks] すべてのデータパックからさがす（{ $n }）
   *[mods] すべてのModからさがす（{ $n }）
}
pages-empty-clear = 検索をクリア
pages-empty-catalog = Modrinthで「{ $query }」をさがす

pages-group-world = ワールド「{ $name }」

pages-group-series = シリーズ「{ $name }」

pages-group-addons = 「{ $name }」と追加Mod

pages-group-other-authors = ほかの人が作ったもの

pages-group-no-category = カテゴリーなし

pages-group-alone = 単独のもの

pages-row-spare = むだなコピー：となりに { $version } があります。ゲームが使うのは1つだけです
pages-row-not-mod = Modではなさそうです。ゲームは読みこみません
pages-row-not-mod-why = Modではなさそうです。ゲームは読みこみません（{ $why }）

pages-row-unused = 今は使っているModがありません

pages-row-needed = 必要としているもの：{ $names }

pages-row-remove-tip = バックアップに入れます。「{ history-title }」でもどせます
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }、{ $version }、{ pages-pill-off }
           *[yes] { $name }、{ $version }
        }
        [no] { $on ->
            [no] { $name }、{ pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }：{ $name }

pages-crashes-none = クラッシュはありません

pages-crashes-none-text = ゲームがクラッシュしたら、ここに、何がこわれたか、どのModが関係しているか、何をためせばいいかが出ます。

pages-crashes-calm = 今は落ち着いています

pages-crashes-calm-text = 最近のクラッシュは、もうおきていません。念のため、そのときのことを下に出しています。

pages-crashes-fresh = ゲームが最近クラッシュしました：原因は{ $n }種類

pages-crashes-fresh-text = 同じクラッシュはひとまとめです。それぞれに、何がこわれたか、どのModが関係しているか、何をためせばいいかがあります。

pages-crashes-old = 古いクラッシュ — もうおきていません（{ $n }）
pages-crashes-new = ゲームがクラッシュしました。何がこわれたか、何をためせばいいかは「{ main-nav-crashes }」にあります。
pages-crashes-new-startup = ゲームが始まりませんでした。理由と、どうすればいいかは「{ main-nav-crashes }」にあります。

pages-crash-report = ゲームがクラッシュしました{ $n ->
        [1] {""}
       *[other] （{ $n }回）
    }

pages-crash-startup = ゲームが始まりませんでした{ $n ->
        [1] {""}
       *[other] （{ $n }回）
    }

pages-crash-driver = グラフィックスカードのドライバーでエラーがおきました{ $n ->
        [1] {""}
       *[other] （{ $n }回）
    }

pages-crash-memory-out = パソコンのメモリが足りませんでした{ $n ->
        [1] {""}
       *[other] （{ $n }回）
    }

pages-crash-open-log = ログを開く

pages-crash-open-report = レポートを開く

pages-crash-open-tip = メモ帳で開きます

pages-crash-open-gz-tip = ファイルをフォルダーの中で見せます。圧縮されているからです

pages-crash-where = こわれた場所：{ $kind ->
        [block] ブロック
        [mob] Mob
        [item] アイテム
       *[picture] 画像
    }「{ $name }」

pages-crash-suspects = 関係しているMod

pages-crash-pack = リソースパック：ゲームがこわれたところを変えていて、そのときオンでした

pages-crash-pack-off-tip = ゲームの設定でパックをオフにします。ボタンひとつでまたオンにできます

pages-crash-calm = そのあと{ $n }回あそびましたが、クラッシュはもうおきていません。

pages-crash-after = クラッシュは、{ $ago }の変更のあとから始まりました：{ $steps }{ $rest ->
        [0] {""}
       *[other] {" "}ほか{ $rest }件
    }。それまで順調だったなら、元にもどしてみてください。

pages-crash-undo = 元にもどす

pages-crash-changed-since = このクラッシュのあと、もうModを変えています（{ $ago }）。ゲームに入って、またおきるか確かめてください。

pages-crash-later = そのあと、ゲームは始まりましたが、ワールドに入って落ち着いて終わるまであそんだことが、まだありません。あそんだら、このクラッシュは古いほうへ移ります。

pages-crash-came-back = このクラッシュは、一度なくなって、またもどってきました。

pages-crash-details = 詳細
pages-crash-hide = ホームで非表示にする
pages-crash-show = ホームに再表示する
pages-crash-started = その後、ゲームは起動しました。

pages-crash-shaders = クラッシュのときのシェーダー：{ $list }

pages-crash-shaders-off = オフ

pages-crash-memory = ゲームのメモリは最大 { $memory } でした

pages-crash-mib = MB

pages-crash-times = いつ：{ $list }

pages-changed-none = 最後にクラッシュしなかったゲーム（{ $calm }）から、Modとリソースパックは変わっていません。

pages-changed-head = 最後にクラッシュしなかったゲーム（{ $calm }）から変わったこと

pages-changed-pack-on = リソースパック「{ $name }」がオンになりました

pages-changed-pack-off = リソースパック「{ $name }」がオフになりました

pages-changed-added-mod = Mod「{ $name }」{ $version }が追加されました

pages-changed-added-library = ライブラリ「{ $name }」{ $version }が追加されました

pages-changed-removed-mod = Mod「{ $name }」がはずされました

pages-changed-removed-library = ライブラリ「{ $name }」がはずされました

pages-changed-version = 「{ $name }」：{ $then } から { $now } になりました

pages-changed-suspect = これもクラッシュに関係しています

pages-changed-versions-tip = 前のバージョン { $version } にもどせます

pages-changed-more = ほか{ $n }件の変更

pages-tip-memory = { $gb } GBにする

pages-tip-memory-tip = ランチャーのインストールのメモリを変えます。「{ history-title }」でもどせます

pages-tip-copy-path = パスをコピー

pages-tip-copied = コピーしました

pages-tip-graphics = グラフィックスの設定

pages-tip-graphics-tip = Windowsのグラフィックスの設定が開きます

pages-tip-versions-tip = このModのほかのバージョンを入れます

pages-tip-cleanup-tip = 何がどれだけ場所を取っているか見て、古いものを消します

pages-why-named = Modローダーが、このModの名前を出しました

pages-why-owner = { $kind ->
        [block] このModのブロックです
        [mob] このModのMobです
        [item] このModのアイテムです
        [picture] このModの画像です
       *[other] このModのものです
    }

pages-why-code = エラーのとき、このModのコードが動いていました

pages-why-mixin = ゲームがこわれたところに、自分のコードを入れていました

pages-why-engine = ほとんどのエラーが通る場所にいます。それ自体が悪いことはめったにありません

pages-why-gone = 今は入っていません

pages-why-updated = それからアップデートされました：前は { $then }、今は { $now }

pages-authors-looking = このエラーを、Modを作った人が知っているか、さがしています…

pages-authors-search = Modを作った人のところでさがす

pages-authors-search-tip = GitHubのModのページで、にたエラーの知らせをさがします

pages-authors-error = うまくいきませんでした。Modを作った人のところでさがせません：{ $error }

pages-authors-none = Modを作った人のところに、にた知らせはありませんでした。

pages-authors-open = Modのエラーのページを開く

pages-authors-open-tip = ここで、クラッシュのことを作った人に伝えられます

pages-authors-known = Modを作った人は、このエラーを知っています

pages-authors-alike = Modを作った人のところに、にたものがあります。これかもしれません

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] まだ直っていません
        [fixed] 直ったことになっています。新しいバージョンで直るはずです
       *[closed] 直さずにとじられました
    } · { $when }に更新

pages-settings-mod-tip = このModの設定です。Mod本体と同じものです

pages-settings-shader-tip = このシェーダーの設定です。Irisと同じものです

pages-one-shader = シェーダーを1つ選んでください。同時に使えるのは1つだけです。

pages-fix-wait = 修正はすでに待機中か、Mod のバージョンが固定されています。
