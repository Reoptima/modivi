common-quote = 「{ $text }」

common-list-sep = {"、"}

common-close = とじる

common-cancel = キャンセル

common-back = 戻る

common-stop = 止める
common-pause = 一時停止

common-beta = ベータ
    .text = この項目は新しく、使えますが、まだ変わることがあり、間違いがあるかもしれません。

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = 並び順
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = くわしく

common-memory-unknown = パソコンにメモリがどれだけあるか、わかりませんでした。
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] 「クライアントをインストール」（「Install client」）
       *[other] 「Install client」
    }
common-install-server = { $loader ->
        [NeoForge] 「サーバーをインストール」（「Install server」）
       *[other] 「Install server」
    }

common-group-off = 持っているけどオフ — オンにする

common-close-game-first = 先にゲームを閉じてください：ゲームは閉じるときに自分の設定を書き直します。
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = パソコンと同じ
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }：{ $choice }
common-ver-update = { $from } から { $to } へ

common-bulk-all = ぜんぶ選ぶ

common-bulk-picked = 選んだ数：{ $n }

common-bulk-clear = 選ぶのをやめる

# Undo or delete a backup that is no longer there.
common-backup-missing = このバックアップは使えません。削除されたか、すでに変更が元に戻された可能性があります。

# Gallery and mod screenshots.
common-picture = 全 { $total } 枚のうち { $n } 枚目

# Shared action on two pages.
common-delete-forever = 完全に消す

# Shared action on two pages.
common-check-again = もう一度たしかめる
