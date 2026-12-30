scan-profile-plain = { $mc } — Modなし

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = Modなしのゲーム

scan-file-not-pack = パックではありません

scan-file-broken = ファイルが壊れています
# Temporary read failure during a scan, also shown when sharing.
scan-unread = { $file }を読み取れませんでした。少し待ってからもう一度確認してください。
scan-unread-short = まだファイルを読み取れません

scan-file-not-resourcepack = リソースパックではありません（パックが中に入っているアーカイブかもしれません）

scan-file-not-shader = シェーダーではありません

scan-file-not-datapack = データパックではありません
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = PaperとSpigotのサーバー用のプラグインで、Modではありません

scan-folder-mods = Mod

scan-folder-packs = リソースパック

scan-folder-shaders = シェーダー

scan-folder-datapacks = データパック
scan-folder-plugins = プラグイン

scan-folder-world = ワールド「{ $world }」のデータパック

scan-fix-remove = 外す

scan-fix-remove-old = 古いほうを外す

scan-fix-remove-name = 「{ $name }」を外す

scan-fix-update = 「{ $name }」をアップデート

scan-fix-loader = { $loader }を{ $version }にアップデート

scan-fix-download = 「{ $name }」をダウンロード

scan-fix-replace = { $version }に入れ替える

scan-library-off = ほかのModに必要な「{ $name }」がオフになっています。
scan-library-choice = 「{ $mod }」に必要なModを選べませんでした。一覧でオフのModを確認してください。
scan-enable-changed = Modをオンにできませんでした。ゲームとファイルをもう一度確認してください。
scan-fix-enable = 「{ $name }」をオンにする
scan-fix-off = 「{ $name }」をオフにする
scan-fix-keep-on = オンのままにする

scan-fix-config-back = 元に戻す

scan-fix-config-reset = 設定をリセット

scan-loader-new = { $loader }の新しいバージョン{ $version }が出ました（今は{ $have }）。アップデートしなくても大丈夫ですが、新しいModの中には、これが必要なものがあります。
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = { $loader }の新しいバージョン{ $version }が出ました（今は{ $have }）。このゲームのバージョンは、手作業で設定されたもののようです。追加されたものが消えないように、Modiviは変更しません。サイトのインストーラーを使うと、追加されたもののない新しいバージョンがとなりに入ります。アップデートしなくても大丈夫ですが、新しいModの中には、これが必要なものがあります。

scan-loader-new-other = { $loader }の新しいバージョン{ $version }が出ました（今は{ $have }）。これは{ $launcher }が入れるので、アップデートはインスタンスの設定からできます。アップデートしなくても大丈夫ですが、新しいModの中には、これが必要なものがあります。
scan-loader-new-server = { $loader }の新しいバージョン{ $version }が出ました（サーバーは{ $have }）。サーバーを作ったときと同じインストーラーでアップデートできます。アップデートしなくても大丈夫ですが、新しいModの中には、これが必要なものがあります。

scan-stray = 「{ $folder }」フォルダーに「{ $file }」があります。ゲームはこういうファイルを使いません。たぶん、いらないものです。
scan-nested = 「{ $mods }」の中の「{ $folder }」フォルダーにModが{ $n }個あります。ゲームは「{ $mods }」の中のフォルダーからはModを読み込みません。

scan-config-broken = 「{ $name }」の設定が壊れています（ファイル「{ $file }」、{ $line }行目）。このせいでゲームが起動しないことがあります。

scan-config-broken-file = 設定ファイル「{ $file }」が壊れています（{ $line }行目）。このせいでゲームが起動しないことがあります。

scan-twice = 「{ $name }」が2つ入っています。ゲームが使うのは1つだけなので、古いほうを外すといいです。

scan-not-a-mod = 「{ $file }」はModではなさそうです。ゲームは読み込みません。

scan-not-a-mod-why = 「{ $file }」はModではなさそうです。ゲームは読み込みません（{ $why }）。

scan-wrong-loader = 「{ $name }」は{ $wants }用です。選択したゲームの{ $have }では動きません。
# Multiple loaders and no reliable last launch.
scan-choose-game = 最後に遊んだバージョンがわかりません。Modを確認するには、画面上部でゲームのバージョンを選んでください。

scan-server-only = 「{ $name }」はサーバー専用です。ふつうのゲームでは何もしません。
scan-client-only = 「{ $name }」はクライアント専用Modです。サーバーにはいらず、サーバーが起動しなくなることがあります。
scan-client-skipped = 「{ $name }」はクライアント専用Modです。サーバーは読み込みません。じゃまにはなりませんが、ここにはいらないので外しても大丈夫です。

scan-dep-missing = 「{ $name }」には、もう1つModが必要です。「{ $mod }」{ $count ->
        [0] {""}
       *[other] {" "}（バージョン{ $rule }）
    }ですが、入っていません。{ $search ->
        [failed] {" "}Modrinthで見つけられませんでした。名前で探してください。
        [unfit] {" "}Modrinthには、あなたのゲームに合うバージョンがありません。
       *[other] {""}
    }

scan-wrong-game = 「{ $name }」は別のバージョンのゲーム用です（必要なのは{ $rule }、今は{ $have }）。

scan-dep-version = 「{ $name }」には、「{ $dep }」の別のバージョンが必要です。必要なのは{ $rule }ですが、入っているのは{ $have }です。{ $installer ->
        [yes] {" "}{ $dep }は、インストーラーでアップデートしてください。
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = 「{ $name }」は「{ $mod }」の別のバージョンでしか動きません。必要なのは{ $rule }ですが、ほかのModに合うのは{ $other }です。一緒には起動しません。
scan-dep-optional = 「{ $name }」は、「{ $dep }」のどのバージョンでも動くわけではありません。使えるのは{ $rule }ですが、入っているのは{ $have }です。このまま両方があると、ゲームは起動しません。

scan-rule-or = {" "}または{" "}

scan-breaks = 「{ $name }」と「{ $other }」は一緒に動きません。作った人がそう書いています。どちらか1つにしてください。

scan-conflicts = 「{ $name }」と「{ $other }」は、一緒だとうまく動かないかもしれません。作った人がそう書いています。

scan-incompatible = 「{ $name }」と「{ $other }」は一緒に動きません（Modrinthにそう書いてあります）。どちらか1つにしてください。
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] 「{ $name }」{ $version } は、「{ $other }」のバージョン { $new } にはない部分を使っています。
   *[0] 「{ $name }」{ $version } は、「{ $other }」のバージョン { $new } にはない部分を使っているため、正しく動かないことがあります。
}

scan-unused-library = 「{ $name }」はほかのModのためのライブラリですが、今は使っているModがありません。外しても大丈夫です。

scan-bad-file = 「{ $folder }」フォルダーの「{ $file }」：{ $problem }。

scan-datapack-format = ワールド「{ $world }」のデータパック「{ $name }」は別のバージョンのゲーム用なので、動かないかもしれません（フォーマット{ $lo }–{ $hi }、必要なのは{ $want }）。

scan-pack-format = { $state ->
        [on] ゲームはリソースパック「{ $name }」を別のバージョン用と見なすので、起動するときにオフにします。オンのままにもできますが、絵の一部がおかしく見えるかもしれません
       *[off] リソースパック「{ $name }」は別のバージョンのゲーム用です。絵の一部がおかしく見えるかもしれません
    }{ $told ->
        [no] {""}
       *[yes] （フォーマット{ $lo }–{ $hi }、必要なのは{ $want }）
    }。

scan-pack-missing = リソースパック「{ $name }」はゲームでオンになっていますが、ファイルがありません。ゲームが起動するときに、リストから自動で外れます。

scan-project-gone = Mod「{ $name }」がModrinthからまるごと消えました。前はありました。Modにウイルスが見つかったときに起きることもありますが、作った人が消しただけのこともあります。理由がわかるまで、外しておくのがおすすめです。

scan-version-gone = あなたの「{ $name }」のバージョンが、Modrinthから消されました。ふつうは古いバージョンが消されますが、ウイルスのあるバージョンが消されることもあります。別のバージョンを入れるのがおすすめです。

scan-unknown-origin = Mod「{ $name }」がどこから来たのかわかりません。Modrinthに、そのファイルはありません。自分でCurseForgeやGitHubや作った人のサイトからダウンロードしましたか？ それなら問題ありません。思い出せないなら、外したほうがいいです。

scan-world-lacking = { $place }では、Mod「{ $name }」を使って遊びましたが、今は{ $state ->
        [off] オフになっています
       *[missing] ありません
    }。それなしでそこに入ると、そのModのものが永久になくなってしまいます。

scan-overlap = 「{ $pack }」は、「{ $other }」の画像を{ $n }枚置き換えています。これは問題ありません。パックはそういうものです。

scan-keep-fits = このバージョンは、新しいゲームにも合います

scan-keep-likely = たぶんそのまま動きます

scan-keep-unknown = Modrinthにありません。作った人のサイトで調べてください
