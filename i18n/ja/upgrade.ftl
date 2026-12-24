
upgrade-loading = どんなバージョンが出ているか調べています…

upgrade-error = うまくいきませんでした。バージョンのリストを調べられません：{ $error }


upgrade-newest = あなたは、もういちばん新しいバージョン（{ $version }）です。調べるものはありません。

upgrade-target = 新しいバージョン：

upgrade-check = チェック

upgrade-snapshots = テスト版も表示する

upgrade-snapshots-tip = スナップショットとプレリリースです。本物のバージョンの前に出ます

upgrade-ok = { $version } に切りかえられます

upgrade-ok-text = { $out }個のModは、もうこのバージョン用が出ています{ $likely ->
        [0] {""}
       *[other] 。のこりの{ $likely }個は、たぶんそのまま動きます
    }。

# In place of it when there are no mods.
upgrade-ok-none = このゲームにはModがないので、確認するものはありません。
upgrade-wait = Minecraft { $version } 用の準備ができていないModがあります

upgrade-wait-text = { $all }個のうち{ $out }個が、もう出ています{ $likely ->
        [0] {""}
       *[other] 。さらに{ $likely }個は、たぶんそのまま動きます
    }。{ $wait }個のModは、まだ動きません。待ってもいいですし、それらなしで切りかえてもいいです。その場合は、こちらでオフにします。

upgrade-go-title = { $version } に切りかえる

upgrade-go-about = もう出ているものをアップデートして、動かないものをオフにして、ランチャーを切りかえます。先に見せて、聞きます。ボタンひとつでもどせます。

upgrade-go-no-loader = { $version } 用の{ $loader }は、まだ出ていません。まだ切りかえられません。

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Modiviがボタンひとつで切りかえられるのはFabricかQuiltのゲームだけで、このゲームにはModローダーがありません。ランチャーで { $version } を選ぶだけです。
upgrade-go-only-fabric-quilt = ボタンひとつで切りかえられるのは、FabricとQuiltのときだけです。
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = このゲームのバージョンは、手作業で設定されたもののようです。追加されたものが消えてしまうので、自動では切りかえません。{ $loader }のインストーラーを使うと、ランチャーに新しいバージョンが追加され、このバージョンもそのまま残ります。
upgrade-go-theirs = このゲームのバージョンは{ $launcher }が変えます。インストールの設定で変えられます。新しいバージョン用のModは、そのあとここで更新できます。並べて新しいものを作るのも、そちらでできます。

upgrade-go-prism = このインスタンスのバージョンは{ $launcher }が変えます。{ $version } とあなたのModを入れた新しいものなら、Modiviが並べて入れられます。
upgrade-go-beside = { beside-way }…
upgrade-go = { $version } に切りかえる…

upgrade-bar-tip = 緑はもう出ているもの、青はたぶん動くもの、オレンジはまだ動かないもの、灰色はわからないものです

upgrade-library = ライブラリ
upgrade-held = 必要な{ $library }がまだ出ていません

upgrade-version = バージョン { $version }

upgrade-packs = リソースパック：新しいバージョンが出ているのは、{ $all }個中{ $ok }個です（パックは、アップデートしなくても動くことがよくあります）。

upgrade-shaders = シェーダー：新しいバージョンが出ているのは、{ $all }個中{ $ok }個です（パックは、アップデートしなくても動くことがよくあります）。

upgrade-ready-out = もう出ている
    .sub = 対応バージョンがある
    .about = もう出ているもの：新しいバージョン用のバージョンがあります

upgrade-ready-likely = たぶん
    .sub = そのまま動く
    .about = たぶん動くもの：作った人が新しいバージョンを禁止していませんが、たしかではありません

upgrade-ready-not-yet = まだ
    .sub = まだ動かない
    .about = まだ出ていないもの：まだ動かないので、新しいバージョンを待ちます

upgrade-ready-unknown = わからない
    .sub = Modrinthにない
    .about = わからないもの：Modrinthにありません。作った人のサイトで調べてください

upgrade-switch = Minecraft { $mc } に切りかえますか？
    .ok = { $mc } に切りかえる

upgrade-switch-test = これはテスト版のゲームです。エラーが出やすく、対応するModもあまり出ていません。

upgrade-switch-worlds = { $place }には、{ $mc } にまだ対応していないModのものがあります。そのModが出るまで、新しいバージョンではそこに入らないでください。入ると、そのModのものがずっとなくなってしまいます。

upgrade-switch-up = アップデートする
    .card = アップデート
    .short = 対応バージョンがある
    .about = { $mc } 用のバージョンをModrinthからダウンロードします。古いファイルはバックアップに入れます。

upgrade-switch-keep = そのまま
    .card = そのまま
    .short = たぶん動く
    .about = このModにはさわりません。それぞれにわけが書いてあります。たぶんそのまま動きますが、たしかではありません。

upgrade-switch-off = オフにする
    .card = オフ
    .short = まだ動かない
    .about = 新しいバージョンはまだなく、古いものは新しいゲームでは動きません。ファイルは残るので、出たらオンにできます。チェックをはずすと、Modはオンのままで、ゲームはたぶん動きません。

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — 必要な{ $library }がまだ出ていません
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — 新しいMod。これがないと動かないもの：{ $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = チェックは途中まで。ファイルの一部を先に読めませんでした：{ $names }

upgrade-step-worlds =
    ワールドを
    コピーする
    .tip = 切りかえる前に、チェックしたワールドのコピーを作ります。ひとつでも失敗したら、切りかえは始めません。
upgrade-step-loader =
    { $name } { $loader }
    { $mc } 用
    .tip = 新しいバージョン用のModローダーを入れて、ランチャーのインストールをそちらに切りかえます。メモリなどの設定はそのままです。

upgrade-step-mods =
    Modを
    アップデートとオフに
    .tip = 新しいバージョンはModrinthからだけダウンロードして、チェックします。何も消しません。古いファイルはバックアップに、オフにしたものはフォルダーに残ります。

upgrade-step-play =
    「プレイ」をおすと
    ランチャーがゲームを入れる
    .tip = ゲーム { $mc } の本体は、「プレイ」をおしたときにランチャーがダウンロードします。数分かかります。

upgrade-step-undo =
    やめたくなったら
    「元にもどす」
    .tip = 「{ history-title }」のボタンひとつで、ぜんぶもどります。新しいバージョンで開いたワールドは、切りかえる前に作ったコピーからもどります。

upgrade-window-how = どうなるか

upgrade-window-mods = Modはどうなるか


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
