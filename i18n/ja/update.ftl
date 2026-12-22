update-note = { $beta ->
        [0] Modiviの新しいバージョンが出ました：{ $version }
       *[other] Modiviのベータ版が出ました：{ $version }
    }

update-note-open = 新しいところ
update-note-compact =
    { $note }
    { $button }

update-note-getting = 新しいModiviをダウンロード中… { $percent }%

update-note-ready = 新しいModiviをダウンロードして確認しました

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

update-ready = 完了：新しいバージョンを入れて、確認しました。今すぐModiviを再起動しますか？

update-ready-later = 今でなければ、次にModiviを起動したときに新しいバージョンが開きます。

update-restart = 再起動
    .busy = 変更が終わるまで待ってください

update-not-now = { update-later }

update-restarting = 新しいバージョンを開いています…

update-failed = アップデートできませんでした：{ $error }

update-error-answer = GitHubからよくわからない答えが返ってきました

update-error-busy = GitHubから待つように言われました。このコンピューターからの質問が今は多すぎます。1時間ほどしてからもう一度試してください

update-error-sums = このバージョンにはファイルを確かめるためのリストがありません。確かめられないものは入れません

update-error-damaged = ダウンロードしたファイルがGitHubのものと一致しません。途中で壊れたようです。何も変えていません

update-error-folder = Modiviがあるフォルダーのファイルを変える許可がありません。GitHubのページから新しいバージョンをダウンロードして、今のものと置き換えてください

update-error-start = 新しいバージョンが起動しなかったので、前のものに戻しました

update-error-start-file = 新しいバージョンが起動しませんでした。前のものはここにあります：{ $file }。名前から「.old」を消せば、また使えます

update-done = Modiviをアップデートしました：今のバージョンは{ $version }です

update-news-kicker = { $version }の新しいところ

update-news-title = Modiviの新しいところ

update-news-again = この記事は設定からもう一度開けます。

update-news-ok = わかった

update-section = Modiviのアップデート

update-auto = Modiviの新しいバージョンを知らせる

update-auto-hint = 1日に1回、新しいバージョンが出ていないかGitHubに聞きます。ダウンロードするのは、あなたが自分で「アップデート」を押したときだけです。

update-betas = Modiviのベータ版も知らせる
update-betas-hint = ベータ版はほぼ完成ですが、エラーがあることもあります。チェックがないときは、安定版だけを知らせます。
update-betas-stays = もっと新しい安定版が出るまで、Modiviはこのベータ版のままです。

update-version = { $beta ->
        [0] 今のバージョンは{ $version }です。
       *[other] 今のバージョンはベータ版{ $version }です。
    }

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
