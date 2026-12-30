mcp-title = AIアプリ
mcp-about = このパソコンのClaude、ChatGPT、そのほかのAIが、Modiviを通してあなたのModを扱えるようになります。Modivi自身にAIは入っていません。
mcp-tools = AIがModiviに質問するのを許可する
    .hint = Mod、問題、クラッシュ、設定、ワールドの名前がAIに見えます。
mcp-deeds = ゲームを変えてもよい
    .hint = Modを入れる、アップデートする、オフにする、設定を変える。先に計画を見せます。
mcp-alone = 「{ mcp-plan-yes }」ボタンなしですぐに行う
    .hint = AIが自分で決めます。「{ history-title }」で元に戻せます。
mcp-private = Modiviの答えは、あなたがつないだAIに送られます。
    .hint = パソコンのユーザー名、プレイヤー名、フォルダー、サーバーのアドレス、チャットは、Modiviが答えから取りのぞきます。
mcp-past = チェックの対象は、AIがModiviを通してすることです。
    .hint = AIがパソコンのファイルを自分で開ける場合は、Modiviを通さずにゲームを変えることもできます。そうした変更は、Modiviでは元に戻せません。
mcp-connect-open = 接続…
mcp-history = AIが変えたこと
mcp-moved = Modiviの場所が変わったので、AIはModiviを見つけられません。もう一度接続してください。
mcp-connect = AIを接続する
mcp-connect-needs = このパソコンに入っているアプリが必要です。ブラウザーやスマートフォンからは使えません。
mcp-connect-place = AIは、今ある場所からModiviを起動します。でも、そのフォルダーは中身が消されることがあります。先にModiviを決まった場所に移してください。
mcp-connect-drag = Modiviは一時的な場所から開かれています。あとになると、AIはそこでModiviを見つけられません。Modiviを「アプリケーション」フォルダーにドラッグして、そこから開いてください。
mcp-claude = Claude
mcp-claude-about = ClaudeがModiviのページを開くので、そこで「インストール」を押してください。赤い警告は、ファイルから入れる拡張機能すべてに表示されます。
mcp-claude-connect = Claudeに接続
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPTがModiviのページを開くので、そこで「接続」を押してください。Codexも一緒に接続されます。
mcp-chatgpt-again = ChatGPTにもうModiviがある場合は、先に削除してから接続してください。そうしないと、ChatGPTは前の場所からModiviを起動しつづけます。
mcp-chatgpt-connect = ChatGPTに接続
mcp-connect-shown = { $app }でModiviのページが開きました。
mcp-connect-none = このパソコンに{ $app }のアプリが見つかりませんでした。
mcp-connect-failed = { $app }でModiviのページを開けませんでした。
mcp-other = ほかのアプリ
mcp-other-about = MCPでプログラムを接続できるアプリなら使えます：LM Studio、Claude Code。
mcp-other-copy = 設定をコピー
mcp-other-copied = コピーしました。アプリの設定に貼り付けてください。
mcp-connect-then = あとは、ふつうの言葉でAIに頼むだけです。例：「ゲームがクラッシュする理由をModiviで調べて、直して」。
mcp-connect-age = 年齢の決まりはAIごとに違います
mcp-page = あなたのMinecraft: Java EditionのMod、クラッシュ、設定。Modiviで許可したときだけ変更します。
mcp-page-short = あなたのMinecraft: Java EditionのMod、クラッシュ、設定
mcp-alone-ask = AIが自分で決めるのを許可しますか？
mcp-alone-does = 確認なしですぐに、Modを入れたり、アップデートしたり、オフにしたり、設定を変えたりします。ModはModrinthからだけ入れ、古いファイルはコピーに残ります。
mcp-alone-risk = AIは間違えることも、他人が書いたModの説明を信じてしまうこともあります。完全に消すことや、ワールドを変えることはできません。新しくてあまり知られていないModは、それでもあなたがボタンを押すまで待ちます。
mcp-alone-yes = 許可する
mcp-plan = AIからの提案：変更{ $n }件
mcp-plan-reads = AIが変更を提案しています
mcp-plan-reading = どうなるか確かめています…
mcp-plan-back = AIが元に戻したいと言っています
mcp-plan-from = { $app } · { $ago } · ゲーム{ $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = AI
mcp-plan-words = AIの言葉です。Modiviは確かめていません：
mcp-plan-changed = その間にゲームのファイルが変わったので、計画を計算し直しました。もう一度見てください。
mcp-plan-yes = 適用
mcp-plan-no = 断る
mcp-do = { $act ->
        [update] { $name }をアップデートする
        [older] { $name }を前のバージョンに戻す
        [add] { $name }を入れる
        [on] { $name }をオンにする
        [off] { $name }をオフにする
        [remove] { $name }を外す
       *[copy] ワールド「{ $name }」をコピーする
    }
mcp-do-settings = Mod「{ $name }」の設定
mcp-do-options = ゲームの設定
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }：{ $from } → { $to }
mcp-how-modrinth = { $versions } · Modrinthから
mcp-how-worlds = { $place }に、このModのブロックやアイテムがあります。{ $lost ->
        [off] Modがないとなくなります
       *[older] 古いバージョンでは一部がなくなります
    }。{ $copy ->
        [made] { $n ->
            [1] 先にModiviがこのワールドをコピーします。
           *[other] 先にModiviがこれらのワールドをコピーします。
        }
       *[there] { $n ->
            [1] このワールドのコピーはもうあります。
           *[other] これらのワールドのコピーはもうあります。
        }
    }
mcp-wait-copy = ワールド「{ $world }」をコピーできません：{ $why }
mcp-wait-room = ワールドのコピーに必要な空きが{ $lack }足りません。
mcp-wait-unread = 「{ $name }」{ $version }のファイルを読めなかったので、ほかのModに合うかどうかわかりません。
mcp-wait-new = 「{ $name }」は新しくて、あまり知られていないModです。ダウンロードは{ $loads }回、Modrinthに出てから{ $days }日です。
mcp-task = AIの計画：変更{ $n }件
mcp-task-back = AIが変えたことを元に戻す
mcp-failed = AIの計画はうまくいきませんでした。何も変わっていません
mcp-failed-back = AIの変更を元に戻せませんでした
mcp-did = AIが{ $n }件の変更をしました
mcp-did-words = { $ago } · AIの言葉：「{ $why }」
mcp-did-copied = { $n ->
        [1] コピーしたワールド：{ $names }
       *[other] コピーしたワールド：{ $names }
    }
mcp-did-fine = そのあとModiviがゲームをチェックしました。問題はありません。
mcp-did-seen = わかりました
mcp-did-undo = 元に戻す
mcp-did-more = ほか{ $n }件
