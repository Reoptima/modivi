# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = 「{ $name }」の設定
settings-mod-about = Mod本体と同じ設定です。保存したものは「{ history-title }」で元に戻せます。
settings-server-about = サーバーの設定ファイルです。保存したものは、このサーバーの「{ history-title }」で元に戻せます。
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = サーバーとそのModの設定ファイルです。壊れているものは先頭に出ます。サーバーが起動しなくなる原因になるかもしれないからです。保存したものは、このサーバーの「{ history-title }」で元に戻せます。
settings-shader-title = シェーダー「{ $name }」
settings-shader-about = Irisと同じ設定です。このシェーダーでゲームを起動すると反映されます。
settings-all-title = Modの設定
settings-all-about = すべてのModの設定ファイルとシェーダーです。壊れたものはいちばん上にあります。これがあるとゲームが起動しないことがあります。
settings-search = 設定を探す
settings-loading = 設定を読み込んでいます…
settings-save = 保存
    .tip = 先に何が変わるかを見せます。古いファイルはバックアップに移るので、元に戻せます。
settings-undo = 変更を取り消す
    .tip = すべてを、今ファイルに書かれているとおりに戻します
settings-undo-ask = 変更を取り消しますか？
    .text = すべて、今ファイルに書かれている内容に戻ります。
    .stay = 変更を残す
settings-changed = { $n }件の設定が変更されています（まだ保存されていません）
settings-changed-some = まだ保存されていない変更があります
settings-defaults = リセット
    .tip = シェーダーのすべての設定を、作者が決めたとおりに戻します

settings-leave = 変更を保存しますか？
    .text = 設定が変更されていますが、まだ保存されていません。
settings-leave-drop = 保存しない
settings-leave-stay = キャンセル

settings-check = 何が変わるか確認
    .text = これで合っていますか？うっかり動いたものがあれば、横の「元に戻す」を押してください。
settings-check-warn = 合わない値だと、Modやシェーダーが壊れてゲームが起動しないことがあります。そのときは「{ history-title }」で元に戻せます。
settings-check-wait = 数秒待って、リストを見てください。うっかり変わったものがあるかもしれません
settings-check-back = 設定に戻る
    .tip = まだ何も保存しない
settings-check-keep = 元に戻す
    .tip = 前のままにする：{ $value }
settings-check-new = 新しい設定：{ $value }
settings-check-gone = ファイルから削除、前は：{ $value }
settings-check-text-only = 「{ $file }」のテキストが変更されました。

settings-none = このModには、Modiviが変更できる設定ファイルがありません。
settings-nothing-found = 見つかりませんでした。
settings-key-tip = ファイル内：{ $key }
settings-tip-range = { $from }から{ $to }まで
settings-tip-default = 初期値：{ $value }
settings-default = 初期値
    .tip = Modが決めた値に戻します：{ $value }
settings-on = オン
settings-off = オフ
settings-more = さらに{ $n }件表示
settings-as-text = テキストで
    .tip = ファイル全体を書かれたとおりに表示して、手で直します
settings-as-list = 一覧で
settings-file-gone = このファイルはまだありません。ゲームを起動すると、Modがもう一度作ります。
settings-locked = このファイルはModiviでは変更しません。文字が古い方式で書かれていて、保存すると文字化けしてしまいます。
settings-only-lists = ここにはリストしかありません。ファイルをテキストで開けば直せます。
settings-not-sure = Modiviはこのファイルを完全には読めません。テキストとしてだけ変更でき、Modiviはエラーを確認しません。
settings-text-ok = エラーはありません
settings-text-bad = { $line }行目にエラー：{ $why }。

settings-broken-title = このファイルは壊れています
settings-broken-text = { $line }行目にエラー：{ $why }。このままだと、ゲームが起動しないことがあります。
settings-back-good = 元に戻す
    .tip = このファイルの最後の正常なコピーに戻します。コピーはModiviが自動で残しています。
settings-reset = リセット
    .tip = ファイルをバックアップに移します。ゲームを起動すると、Modが本来の形で作り直します。
settings-mend = 手で直す

settings-why-empty = ファイルが空です
settings-why-cut = ファイルが途中で終わっています（閉じかっこがありません）
settings-why-quote = 引用符が閉じられていません
settings-why-comment = コメントが閉じられていません
settings-why-colon = 設定名のあとにコロンがありません
settings-why-comma = 設定と設定のあいだにカンマがありません
settings-why-extra = ファイルの終わりのあとに余計なものがあります
settings-why-odd = 意味のわからない書き方があります

settings-shader-none = このシェーダーには独自の設定がありません。
settings-shader-main = メイン
settings-shader-profile = プロファイル
    .tip = シェーダーの作者が用意した設定のセットです。軽いものからきれいなものまであります。
settings-shader-own = カスタム

# In place of the lists when there is nothing in them.
settings-all-empty = 設定はまだありません。Modは、一緒にゲームが起動したときに設定ファイルを作ります。
settings-all-broken = 壊れている
settings-all-mods = Mod
settings-all-shaders = シェーダー
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = サーバーのファイル
settings-all-other = その他のファイル
    .text = これらのファイルは、名前からModと結びつけられませんでした。
settings-all-files = 設定ファイル{ $n }個
settings-all-broken-pill = 壊れている

settings-rejected = この値は使えないため、元の値を残しました。

## File navigation, sources and external changes
settings-unread = ファイルを読み込めませんでした。{ $why }
settings-shader-new = 保存時にファイルが作成されます。
settings-invalid = 値と形式を確認してください。
settings-source-mod = 作者の言語ファイル
settings-source-file = ファイル内のコメント
settings-source-key = Modiviがキーから名前を生成しました。
settings-source = 名前の出典
settings-tip-text = Modiviのヒント · テキストで開くと編集中の内容を確認できます。
settings-external = ファイルが変更されたか利用できません。下書きはこの画面に残っています。
settings-initial = 開いた時点
settings-on-disk = 現在のファイル
settings-draft = 下書き
settings-compare = バージョンを比較
settings-take-disk = このファイルの編集を破棄
settings-keep-mine = 自分の値を反映
settings-no-merge = 安全に統合できません。下書きを破棄する前に必要なテキストをコピーしてください。
settings-old-copy = 正常なコピーに最近の変更が含まれない場合があります。置換前に確認してください。
settings-files-changed = 編集したファイル · { $n }
settings-files-tip = 次の手順でファイルを選択します。他の変更はエディターに残ります。
