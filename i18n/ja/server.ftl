server-title = サーバーをたしかめる

server-about = ゲームのサーバーリスト（「マルチプレイ」）にあるサーバーと、アドレスを入れたサーバーに、ゲーム自身と同じやり方でたずねます。このウィンドウを開いているあいだだけです。
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = サーバーアドレス
    .hint = サーバーアドレス：play.example.org や 192.168.1.5
    .check = たしかめる

server-empty = ゲームにはまだサーバーがありません。

server-empty-how = 上にアドレスを入れるか、ゲームの中でサーバーを追加してください：「マルチプレイ」を押して、「サーバーを追加」を押します。そのあと、ここで「もう一度たしかめる」を押してください。

server-asking = サーバーにたずねています…

server-again = { common-check-again }
    .tip = すべてのサーバーにもう一度たずねます。サーバーのリストも読みなおします。

server-verdict-in = 入れます

server-verdict-version = バージョンOK

server-verdict-maybe = 入れないかも

server-verdict-out = 入れません

server-verdict-gone = 返事がありません

server-no-name = そのアドレスはありません。ゲームに正しく書かれているか、たしかめてください。

server-closed = サーバーから返事がありません。止まっているか、アドレスや[ポート](term-port)がちがいます。

server-silent = このアドレスに何かはありますが、Minecraftのサーバーのようには返事をしません。

server-same-game = ゲームのバージョンは同じです：{ $version }。
    .named = ゲームのバージョンは同じです：{ $version }（{ $server }）。

server-other-game = サーバーのバージョンは { $theirs }、あなたは { $mine } です。ゲームは「バージョンが対応していません！」と言います。サーバーと同じバージョンが必要です。
    .unnamed = サーバーは別のバージョンで、あなたは { $mine } です。ゲームは「バージョンが対応していません！」と言います。サーバーと同じバージョンが必要です。

server-players = 遊んでいる人：{ $online } / { $max }。
    .only = 遊んでいる人：{ $online }。
    .hidden = 何人遊んでいるかは、サーバーが教えてくれません。

server-players-names = 遊んでいる人：{ $online } / { $max } — { $names }。
    .only = 遊んでいる人：{ $online } — { $names }。

server-full = サーバーは満員です。だれかが出たら入れます。

server-other-loader = サーバーのModは { $theirs } 用で、あなたは { $mine } です。このModでは入れません。

server-mods-none = サーバーには、ゲームの側でも必要なModはありません。

server-mods-same = サーバーのModはぜんぶ、同じバージョンであなたにもあります（{ $n }）。

server-mods-missing = サーバーにあって、あなたにないModがあります（{ $n }）：{ $names }。

server-get = 足りないものを入れる（{ $n }）
    .tip = これらのModをModrinthで、サーバーと同じバージョンでさがして、何を入れるか聞きます。

server-get-looking = Modrinthでさがしています…
server-refused = 前回、サーバーに入れませんでした：Modが{ $n }個足りませんでした
server-refused-get = 入れる
    .tip = これらのModをあなたのゲーム向けにModrinthで探して、どれを入れるか聞きます

server-mod-other = { $name }：サーバーは { $theirs }、あなたは { $ours }。

server-mod-versions = ほかのバージョン
    .tip = このModのすべてのバージョン。サーバーと同じものを入れられます。

server-mods-cut = サーバーはModのリストをぜんぶは送ってきませんでした（長すぎます）。届いた分だけたしかめました。

server-neoforge = サーバーはNeoForgeです。どのModがあるかを前もって教えてくれません。ゲームのバージョンだけたしかめました。Modのリストは、たいていサーバーのサイトにあるか、サーバーの持ち主が知っています。

server-no-mods = サーバーはどのModがあるかを教えてくれません（ふつうのサーバーやFabricのサーバーはそうです）。ゲームのバージョンだけたしかめました。Modのリストは、たいていサーバーのサイトにあるか、サーバーの持ち主が知っています。

server-ms = 反応：{ $ms } ms

server-get-title = サーバー「{ $server }」のためにModを入れますか？
    .ok = 入れる

server-get-note = ModはModrinthからだけ入れて、ファイルを一つずつたしかめます。

server-group-same = 持っていない — サーバーと同じバージョンをModrinthからダウンロード

server-group-near = Modrinthにそのバージョンがありません — ほかのバージョンを入れますか？ それだとサーバーに入れないかもしれません。
server-group-newest = サーバーに入るのに足りなかったもの：あなたのゲーム向けの最新版

server-get-line = { $name } { $version }

server-near-line = { $name }：サーバーは { $theirs }、Modrinthには { $ours }

server-get-not-found = あなたのゲーム用のものがModrinthに見つかりません（{ $n }）：{ $names }。どこで手に入るか、サーバーの持ち主に聞いてください。サーバー用のModパックのファイルがあることもよくあります。いまインターネットにつながっていなければ、あとでもう一度ためしてください。

server-get-none = あなたのゲーム用のこれらのModはModrinthに見つかりませんでした。サーバーの持ち主にModパックのファイルをもらってください。
