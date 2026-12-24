# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names }、{ $last }
wait-sentences = { $first }{ $then }
wait-looked = { $days ->
        [0] 今日の{ $time }に調べました。
        [1] 昨日の{ $time }に調べました。
       *[other] { $when }に調べました。
    }
wait-count = { $all }個中{ $n }個のModの準備ができています。

wait-page = Modを待つ
    .about = これがないと切りかえない、というModを選ぶと、{ $version } 用がもう出ているかどうかが「{ main-nav-home }」でわかります。
    .go = { $version } を待つ…
wait-page-next = 次のバージョンを待つ
    .about = Minecraftの新しいバージョンが出たら、どのModの準備ができているかが「{ main-nav-home }」でわかります。
    .go = 次を待つ
wait-page-waiting = { $n }個のModを待っています
wait-page-names = { $names }。
wait-who = 待つModを選ぶ…
wait-stop = 待つのをやめる

wait-choose = Minecraft { $version } を待つ
    .about = これがないと切りかえない、というModを選んでください。選んだModの { $version } 用が全部出たら、「{ main-nav-home }」に切りかえのボタンが出ます。
    .ok = 待つ
wait-choose-ready = { $all }個中{ $n }個のModは、もう準備ができています
wait-choose-list = まだ準備ができていないMod
wait-choose-risk = これがないと、{ $place }にあるものが消えます
wait-choose-held = もう出ていますが、必要な{ $kind ->
        [library] ライブラリ
       *[mod] Mod
    }の{ $needs }がまだです
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = もう出ていますが、まだ{ $needs }といっしょには動きません
wait-choose-stale = 1年以上更新がないので、出ないかもしれません
wait-choose-updated = { $ago }に更新
wait-choose-not-yet = 対応バージョンはまだありません
wait-choose-libraries = ライブラリは選ばなくて大丈夫です。必要なライブラリも出ているModだけを、準備ができたと数えます。
wait-choose-unknown = { $n ->
        [1] { $names }はModrinthのものではないので、調べられません。作者のページを見てください。
       *[other] { $names }はModrinthのものではないので、調べられません。それぞれの作者のページを見てください。
    }
wait-choose-net = 待っているあいだ、Modiviは1日に1回、何が出たかをModrinthと{ $loader }に問い合わせます。

wait-home = Minecraft { $version } を待っています
wait-home-next = Minecraftの次のバージョンを待っています
    .text = いま一番新しいのは { $version } で、もう入っています。次が出たら、どのModの準備ができているかをお知らせします。
wait-home-ready = 待っていたModの Minecraft { $version } 用が全部出ました
wait-home-off = { $n ->
        [1] { $names }はまだ出ていないので、切りかえるとオフになります。
       *[other] { $names }はまだ出ていないので、切りかえるとオフになります。
    }
wait-home-asking = 何が出ているか調べています…
wait-home-silent = 何が出ているか、まだ調べられていません。あとでもう一度試します。
wait-home-loader = このバージョン用の{ $loader }がまだ出ていません。これがないとModは動きません。
wait-home-newer = { $version } がもう出ているので、Modはそちら用に出るかもしれません。
wait-home-held = 残りは{ $name }だけです。もう出ていますが、必要な{ $kind ->
        [library] ライブラリ
       *[mod] Mod
    }の{ $needs }がまだです。
# The same, but there it does not run beside another one, $needs.
wait-home-clash = 残りは{ $name }だけです。もう出ていますが、まだ{ $needs }といっしょには動きません。
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = 新しいバージョンは出ました。あとはファイルのチェックだけです。
wait-home-part = { $n ->
        [1] { $came }はもう出ました。
       *[other] { $came }はもう出ました。
    }残りは{ $rest }です。
wait-home-names = 残りは{ $names }です。
wait-home-old = { $site ->
        [none] これは{ $ago }のようすです。そのあと、ネットにつながっていません。
       *[other] これは{ $ago }のようすです。そのあと、{ $site }が答えません。
    }
wait-newer = { $version } を待つ
wait-how = 切りかえ方
wait-absent = { $version } 用のModをあと{ $n }個待っています
    .about = { $names }。出たら、ここから入れられます。
wait-put = { $version } 用が出ました: { $names }
    .ok = 入れる
wait-missing = ゲームを入れたとき、これらのModには { $version } 用がありませんでした。出たら「{ main-nav-home }」に「{ wait-put.ok }」ボタンが出ます。
wait-missing-out = { $name }: もう出ています
