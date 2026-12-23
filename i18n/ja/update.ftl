update-note = { $beta ->
        [0] Modiviの新しいバージョンが出ました：{ $version }
       *[other] Modiviのベータ版が出ました：{ $version }
    }

update-note-open = 新しいところ
update-note-compact =
    { $note }
    { $button }

update-note-getting = Modivi { $version } をダウンロード中… { $percent }%

update-note-ready = Modivi { $version } をダウンロードして確認しました

update-window = { $beta ->
        [0] Modiviの新しいバージョン：{ $version }
       *[other] Modiviの新しいベータ版：{ $version }
    }

update-window-have = 今は{ $version }です。

update-kicker = { $beta ->
        [0] バージョン{ $version }
       *[other] ベータ版{ $version }
    }

update-news-none = 何が変わったかは書かれていません。

update-go = アップデート
    .tip = 新しいバージョンをGitHubからダウンロードし、壊れていないか確かめてから、今のものと入れ替えます。今のものは、新しいものが起動するまで残しておきます。

update-later = あとで

update-page = GitHubのページ
    .tip = このバージョンをGitHubのサイトで開く

update-beta = これはベータ版です。ほぼ完成ですが、エラーがあることもあります。何かが動かなくなったら、前のバージョンをGitHubからダウンロードできます。

update-no-file = あなたのシステム用の完成したファイルはここにありません。GitHubのページから入手できます。

update-getting = { $total }のうち{ $done }をダウンロードしました

update-cancel = { common-stop }

update-ready = 完了：Modivi { $version } を入れて、確認しました。今すぐ再起動しますか？

update-ready-later = 今でなければ、次にModiviを起動したときにこのバージョンが開きます。

update-restart = 再起動
    .busy = 変更が終わるまで待ってください

update-not-now = { update-later }

update-restarting = Modivi { $version } を開いています…

update-error-answer = GitHubからよくわからない答えが返ってきました

update-error-busy = GitHubから待つように言われました。このコンピューターからの質問が今は多すぎます。1時間ほどしてからもう一度試してください

update-error-sums = このバージョンにはファイルを確かめるためのリストがありません。確かめられないものは入れません

update-error-damaged = ダウンロードしたファイルがGitHubのものと一致しません。途中で壊れたようです。何も変えていません

update-error-folder = Modiviがあるフォルダーのファイルを変える許可がありません。GitHubのページから必要なバージョンをダウンロードして、今のものと置き換えてください

update-error-start = ダウンロードしたバージョンが起動しなかったので、元のものに戻しました

update-error-start-file = ダウンロードしたバージョンが起動しませんでした。元のものはここにあります：{ $file }。名前から「.old」を消せば、また使えます

update-done = 完了：今のバージョンはModivi { $version } です

update-news-kicker = { $version }の新しいところ

update-news-title = Modiviの新しいところ

update-news-again = この記事は設定からもう一度開けます。

update-news-ok = わかった

update-back-title = 安定版 { $version } に戻しますか？
update-back-stays = MOD、ワールド、設定、コピーはそのまま残ります。「{ history-title }」にある変更は、{ $version } でも元に戻せます。
update-back-not = ベータ版にしかないものは、{ $version } にはありません。それを使ってしたことは残ります。そのボタンやページは、新しい安定版が出たらまた使えます。
update-back-queue = 先に、順番待ちの変更を終わらせるか、取りやめてください。{ $version } では読めないことがあります。
update-back-go = { $version }に戻す
    .tip = GitHubからダウンロードして、壊れていないか確認し、今のものと入れ替えます。今のものは、そちらが起動するまで残しておきます。

update-section = Modiviのアップデート

update-auto = Modiviの新しいバージョンを知らせる

update-auto-hint = 1日に1回、新しいバージョンが出ていないかGitHubに聞きます。ダウンロードするのは、あなたが自分で「アップデート」を押したときだけです。

update-betas = Modiviのベータ版も知らせる
update-betas-hint = ベータ版はほぼ完成ですが、エラーがあることもあります。チェックがないときは、安定版だけを知らせます。
update-betas-stays = もっと新しい安定版が出るまで、Modiviはこのベータ版のままです。
update-back = 安定版 { $version } に戻す
    .tip = まず何が変わるかを説明して、確認します
update-back-any = 安定版に戻す

update-version = { $beta ->
        [0] 今のバージョンは{ $version }です。
       *[other] 今のバージョンはベータ版{ $version }です。
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Modiviのバージョン：{ $version }
       *[other] Modiviのバージョン：{ $version }（ベータ版）
    }
    .tip = 「{ update-section }」を開く
update-check = 今すぐ確認
    .tip = 新しいバージョンがないかGitHubに聞く

update-found = { $beta ->
        [0] バージョン{ $version }が出ました：新しいところを見る
       *[other] ベータ版{ $version }が出ました：新しいところを見る
    }

update-latest = いちばん新しいバージョンです。

update-latest-stable = もっと新しい安定版はまだありません。

update-news-open = バージョン{ $version }の新しいところ

update-check-failed = 確認できませんでした：{ $error }
