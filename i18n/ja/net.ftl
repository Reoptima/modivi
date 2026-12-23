net-link-report = 問題を知らせる

net-link-wiki = Wiki

net-link-donate = 作った人を応援する

net-gb = { $gb } GB

net-gb-tenths = { $whole }.{ $tenth } GB

net-installed = 入れました：{ $files }

net-dep-failed = {" "}（必要なものを入れられませんでした。{ $error }）
net-from-fabric = { $name }（Fabricのサイトから）

net-already = もう入っています

net-installed-unchecked = 入れました：{ $name }。ウイルス対策ソフトから返事がなかったので、このファイルはしらべられませんでした。

net-backed-up = バックアップに入れました：{ $name }

net-updated = アップデートしました：{ $name }（バージョン { $version }）

net-disabled = オフにしました：{ $name }
net-enabled = オンにしました：{ $name }

net-restored = 元にもどしました：{ $n }個のファイル

net-wrote = 設定を書き込みました：{ $file }

net-loader-updated = { $loader }を { $version } にアップデートしました

net-launcher-switched = ランチャーをMinecraft { $mc }（{ $loader } { $version }）に切りかえました

net-memory-set = ゲームが使えるメモリが、最大 { $gb } GB になりました

net-failed = エラー

net-loader-no-profile = { $loader }からバージョンの説明が届きませんでした

net-loader-by-hand = { $loader }は、{ $loader }のサイトにある専用のインストーラーでしか入れられません
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = このバージョンに{ $loader }を入れられませんでした。ファイルの作りがインストーラーのものとちがい、どこを変えてよいかわかりません。ファイルは何も変えていません。{ $loader }のサイトのインストーラーを使うと、ふつうのバージョンをとなりに追加できます。

net-no-launcher-profile = ランチャーにバージョン { $version } のプロファイルがありません

net-no-version = Modrinthに { $loader } { $mc } 用のバージョンがありません

net-no-version-plain = ModrinthにModなしのゲーム { $mc } 用のバージョンがありません

net-no-version-any = Modrinthにゲーム { $mc } 用のバージョンがありません

net-no-files = このバージョンにはファイルがありません

net-odd-path = へんな場所です

net-suspicious-link = あやしいリンクです：{ $url }

net-odd-name = へんなファイル名です：{ $file }

net-danger = ウイルス対策ソフトが「{ $file }」に危ないものを見つけたので、このModは入れませんでした

net-github-wait = GitHubに、1分待ってと言われました。続けて何回も検索しすぎました

net-read-enough = 十分に読みました

net-no-ranges = サーバーがファイルを分けて送ってくれません

net-before-start = ファイルのはじまりより前です

net-no-size = 大きさがわかりません

net-unreadable = 読めませんでした

net-file-failed = { $name }: { $why }
net-why-offline = インターネットが切れました。「もう一度」で途切れたところから続けます。
net-why-broke = 接続が3回切れました。「もう一度」で途切れたところから続けます。
net-why-broke-parts = 接続が3回切れました。「{ queue-parts }」で途切れたところから続けます。
net-why-down = { $site } が今は応答しません。数分後にもう一度試してください。
net-why-closed = { $site } はこのネットワークからの接続を受け付けていません。
net-why-gone = このファイルはもう { $site } にありません。
net-why-spoilt = ファイルが2回とも壊れた状態で届きました。
net-why-full = ディスクの空きが足りません。
net-why-denied = ゲームのフォルダーに書き込む権限がありません。
net-why-locked = ほかのプログラムがファイルを使っています。たぶんゲームかランチャーです。
net-why-stopped = 止めました。
net-say-net = { $site } につながりません。インターネットを確かめてください。
net-say-down = { $site } が今は応答しません。数分後にもう一度試してください。
net-say-closed = { $site } はこのネットワークからの接続を受け付けていません。
net-say-busy = { $site } に1分待つよう言われました。続けて頼みすぎました。
net-say-old = { $site } はこのバージョンの Modivi にもう答えません。Modivi をアップデートしてください。
net-say-clock = 本当に { $site } かどうかを確認できません。コンピューターの時計がずれているようです。今日の日付は { $year }/{ $month }/{ $day } になっています。日付と時刻を確かめてください。
net-say-swapped = Modiviと { $site } の間で何かが接続を置き換えています。多くの場合、ウイルス対策ソフトか、学校や職場のネットワークです。別のネットワークで試してください。
net-say-gone = { $site } にありません。消されたのかもしれません。
net-say-odd = { $site } からよくわからない答えが来ました。少したってからもう一度試してください。

net-install-made = Minecraft ランチャーに起動構成「{ $name }」ができました
net-install-there = 起動構成「{ $name }」はもう Minecraft ランチャーにあります
net-install-removed = 起動構成「{ $name }」を片付けました：フォルダーは Modivi のバックアップにあります
net-install-gone = Minecraft ランチャーに起動構成「{ $name }」はありません
net-install-open = 先に起動構成「{ $name }」のゲームを閉じてください
net-install-made-in = { $launcher } に起動構成「{ $name }」ができました
net-install-folder = フォルダー「{ $path }」はもう使われています。起動構成に別の名前を付けてください
net-install-unsafe = フォルダー「{ $path }」は 1 つのゲームのフォルダーではないため、Modivi はまるごと片付けません。起動構成は Minecraft ランチャー自身で片付け、フォルダーはご自分で整理してください

net-settings-stale = 「{ $file }」の設定が変わったので、そのままにしました。設定を開き直してください。

# Old queued settings write without the original fingerprint.
net-settings-legacy = 古いタスクに元のバージョンがありません。設定を開き直してもう一度編集してください。
