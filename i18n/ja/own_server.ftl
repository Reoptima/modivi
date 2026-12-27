# Texts of src/own_server/: "自分のサーバー", a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client (クライアント), its mods the client
# pack (クライアント用MODパック); a mod is client-only, server-only or needed on both.
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

own_server-title = 自分のサーバー
own_server-about = このパソコンのフォルダーにあるサーバーです。ModiviがサーバーのModとクライアント用Modパックをくらべて、同期するのを手つだいます。
own_server-empty = サーバーのフォルダーをModiviに教えてください
    .text = [server.properties](term-properties)、mods フォルダー、起動ファイルがあります。Modivi は結果を modivi フォルダーに保存し、サーバーは起動しません。
own_server-add-first = サーバーのフォルダーをえらぶ
own_server-add = サーバーを追加
    .tip = ほかのサーバーのフォルダーをえらびます
own_server-forget = リストから外す
    .tip = サーバーが消えるのは、このリストからだけです。フォルダーとファイルはそのままです。
own_server-pick = サーバーはどこにありますか？
own_server-reading = サーバーのフォルダーを読んでいます…
own_server-checking = サーバーのModをしらべています…
own_server-gone = { $folder }にはもうサーバーがありません。フォルダーが動かされたか、消されました。

own_server-is-game = ゲームのフォルダーです。サーバーではありません
    .text = { $folder }にはクライアントのファイルが入っています。サーバーなら、[server.properties](term-properties)があるフォルダーをえらんでください。
own_server-as-game = ゲームとして開く
own_server-not-server = ここにはサーバーがありません
    .text = { $folder }には、[server.properties](term-properties)も、サーバーが作るファイルもありません。サーバーを起動しているフォルダーをえらんでください。
own_server-both = ここにはゲームもサーバーもあります
    .text = { $folder }には、クライアントとサーバーのファイルが両方入っています。このフォルダーをサーバーとして開きますか？
    .ok = サーバーとして開く

own_server-on = 起動中
own_server-off = 停止中
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = ModなしのMinecraft { $mc }
own_server-runs-unknown = { $engine } · ゲームのバージョンがわかりませんでした
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = サーバーに[Modローダー](term-loader)がありません。Modはフォルダーに残りますが、動きません。
own_server-answers = サーバーは[{ $address }](term-address)で答えています。プレイヤーは{ $max }人中{ $online }人です
    .note = サーバーが起動しているあいだ、Modiviはサーバーのファイルを変えません。見たり、くらべたりはできます。
own_server-held = サーバーが起動しています。ファイルは使用中です
own_server-silent = [{ $address }](term-address)から答えがありません。サーバーは停止しています
own_server-eula-none = このサーバーは、まだ一度も起動されていません。最初に起動すると、eula.txtというファイルを作って、すぐ止まります。これは、[EULA](term-eula)（Minecraftの使用許諾）に同意してほしいという合図です。
own_server-eula-false = eula.txtにeula=trueと書いていないと、サーバーは起動しません。こう書くのが[EULA](term-eula)への同意になります。内容を読んで、同意するなら自分で書きかえてください。Modiviは代わりに同意しません。
own_server-eula-read = EULAを読む
own_server-eula-open = eula.txtを開く
    .tip = ファイルが文字を書くプログラムで開きます。そこでfalseをtrueに変えて、保存してください
own_server-again = { common-check-again }
    .tip = サーバーのフォルダーをもう一度読んで、起動しているかをたしかめます
own_server-world = ワールドを開く
    .tip = このサーバーのワールドの地図と、プレイヤー、その進捗が見られます。ここでは見るだけで、Modiviはワールドを何も変えません。
own_server-folder = フォルダーを開く
own_server-history = { history-title }
    .tip = このサーバーでModiviが変えたことです。どの変更も元にもどせます。
own_server-problems = サーバーのじゃまになっていること（{ $n }）

own_server-verdict-in = [クライアント用Modパック](term-client-pack)とサーバーは同じです。このModパックがあれば、プレイヤーは入れます
own_server-verdict-maybe = Modは同じですが、{ $n }個のModはバージョンがちがいます。サーバーに入れないかもしれません
own_server-verdict-out = この[クライアント用Modパック](term-client-pack)では、サーバーに入れません
own_server-verdict-game = サーバーは、ゲームのバージョンか[Modローダー](term-loader)がちがいます
own_server-count-not-on-server = クライアント用Modパックのうち、サーバーにないModが{ $n }個あります
own_server-count-not-mine = サーバーにあって、クライアント用ModパックにないModが{ $n }個あります
own_server-count-other = バージョンがちがうModが{ $n }個あります
own_server-mine = クライアント用Modパックは、あなたのゲームのModです：{ $game }
own_server-asking-modrinth = どのModが[クライアント専用](term-client-mod)で、どれが[サーバー専用](term-server-mod)かを、Modrinthにもきいています…
own_server-game-apart = サーバーは{ $server }で、クライアントは{ $mine }です。まず、ゲームのバージョンと[Modローダー](term-loader)を同じにする必要があります。ちがうバージョンのModは、そこでは動きません。
own_server-loader-where = Modiviはサーバーのローダーを変えません。{ $engine }のサイトにある、サーバー用のインストーラーで入れます。
own_server-loader-none = サーバーに[Modローダー](term-loader)がありません。サーバー用のインストーラーで入れます。たとえばFabricのサイトにあります。Modiviはさわりません。
own_server-to-server = サーバーに同期
    .tip = クライアント用Modパックのうち、サーバーに必要なModをサーバーに入れて、ちがうバージョンは入れかえて、クライアント専用のModを外します。先にチェックのついたリストを見せます。
    .ok = 同期する
    .note = サーバーのフォルダー「{ $name }」を変えます。入れかえたものや外したものはコピーに入ります。このサーバーの「{ history-title }」で元にもどせます。
own_server-to-game = サーバーから取り込む
    .tip = サーバーにあって、クライアントにないModと、その新しいバージョンを、クライアントに入れます。先にチェックのついたリストを見せます。
    .ok = 取り込む
    .note = サーバーのフォルダー「{ $name }」からModを持ってきて、あなたのゲームに入れます。「{ history-title }」で元にもどせます。
own_server-share = クライアント用Modパックを共有
    .tip = クライアント用Modパックを、ファイル、画像、Wi-Fiでプレイヤーにわたします。サーバーと同じなら、そのModパックで入れます。
own_server-nothing = 変えるものはありません。もう全部同じです
own_server-running = サーバー「{ $name }」が起動しています
    .ok = { own_server-again }
    .note = サーバーが起動しているあいだ、Modは変えません。サーバーがModをつかんでいて、新しいModは再起動してからでないと動かないからです。サーバーを止めてから「{ own_server-again }」をおしてください。

own_server-group-both = クライアントとサーバーの両方に必要（{ $n }）
    .text = このModは、[クライアント](term-client)とサーバーで同じバージョンにしないと、サーバーに入れません。
own_server-group-server = サーバー専用Mod（{ $n }）
    .text = [サーバー専用Mod](term-server-mod)はサーバーだけで動きます。クライアントになくて、だいじょうぶです。
own_server-group-game = クライアント専用Mod（{ $n }）
    .text = [クライアント専用Mod](term-client-mod)はゲームの中だけで動きます。サーバーには必要ありません。
own_server-group-unknown = 環境が不明（{ $n }）
    .text = ModrinthはこのModを知りませんし、Mod自身も[動作環境](term-side)を書いていません。自分で決めてください。
own_server-group-notes = お知らせだけ（{ $n }）
own_server-row-other = { $name }：クライアントは{ $mine }、サーバーは{ $theirs }
own_server-row-not-on-server = { $name }：サーバーにありません
own_server-row-not-mine = { $name }：クライアントにはありません
own_server-row-same = 同じ（{ $n }）：{ $names }
own_server-row-extra = { $name }は、サーバーにある[クライアント専用Mod](term-client-mod)です。サーバーが起動しなくなるかもしれません
own_server-row-skipped = { $name }は、サーバーにある[クライアント専用Mod](term-client-mod)です。サーバーは読み込まないので、外してもだいじょうぶです
own_server-row-unsure-mine = { $name }：クライアントにあって、サーバーにはありません
own_server-row-unsure-theirs = { $name }：サーバーにあって、クライアントにはありません

own_server-group-put = サーバーに入れる
own_server-group-swap = サーバーはバージョンがちがいます。クライアントのを入れる
own_server-group-extra = クライアント専用Mod。サーバーから外す
own_server-group-out = サーバーにしかないけれど、クライアントにも必要。サーバーから外す
own_server-group-unsure = 環境が不明。サーバーに入れる
own_server-group-take = クライアントに入れる
own_server-group-newer = サーバーのほうが新しい
own_server-group-unsure-game = 環境が不明。クライアントに入れる
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
own_server-line-swap = { $name }：{ $from }から{ $to }へ{ $newer ->
        [theirs] {" "}（サーバーのほうが新しい）
       *[no] {""}
    }
own_server-line-newer = { $name }：{ $from }から{ $to }へ
own_server-line-out = { $name }
own_server-kept = { $name }：サーバー専用Modなので、そのままです

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = プラグイン（{ $n }）
own_server-plugins-none = pluginsフォルダーはまだ空です。
own_server-plugins-update-all = すべて更新（{ $n }）
    .tip = このサーバー用の、Modrinthにある新しいバージョンです。先に、何が新しくなるかを見せます。
# The tip of a plugin's switch.
own_server-plugin-is-on = プラグインはオンです。オフにしたものはフォルダーに残り、サーバーが読み込まないだけです。
own_server-plugin-is-off = プラグインはオフです。オンにすると、次にサーバーを起動したときに読み込まれます。
# Under a plugin's name, after its version.
own_server-plugin-for-paper = Paper専用
own_server-plugin-not-on-modrinth = Modrinthにありません
own_server-plugin-settings = 設定
# $version: the new version.
own_server-plugin-update = { $version }に更新
own_server-settings = サーバーの設定
    .tip = サーバーのプロパティ（server.properties）など、サーバーの設定ファイルも、Modの設定と同じウィンドウで開けます
    .mods = サーバーのプロパティ（server.properties）と、サーバーのModのconfigフォルダーにある設定を、ゲームのModの設定と同じウィンドウで開けます
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = プラグインではありません
own_server-plugin-is-mod = Modで、プラグインではありません。PaperとSpigotはModを動かしません
own_server-plugin-broken = plugin.ymlが読めません
# $file: the file; $why: one of the three above.
own_server-plugin-bad = pluginsフォルダーに「{ $file }」があります：{ $why }。たぶん、ここには要りません。
own_server-plugin-twice = プラグイン「{ $name }」が2つあります。サーバーが読み込むのは1つだけなので、古いほうを外すのがおすすめです。
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = プラグイン「{ $name }」にはプラグイン「{ $dep }」が必要ですが、見つかりません。それがないと「{ $name }」は起動しません。
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = 「{ $name }」はMinecraft { $api }以降用ですが、サーバーは{ $mc }です。サーバーはこれを読み込みません。
own_server-plugin-paper-only = 「{ $name }」はPaperでしか動きません。このサーバーはSpigotです。
