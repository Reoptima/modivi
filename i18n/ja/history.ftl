history-title = Modiviが変えたこと
history-hint = どの変更も元に戻せます。古いファイルはコピーとして残っています。
history-reading = 変えたことを読んでいます…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = 元に戻せる変更はまだありません。

history-total = コピーが使っている量：{ $size }

history-free = 空きを増やす…
    .tip = 「ディスクの空き」が開きます。1か月より古いコピーを、まとめて消せます。
history-folder = コピーのフォルダーを開く


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = { $when }の記録と同じファイルがあります。ディスクには1つ分だけ置かれています

history-what-exactly = 詳しく：{ $n }個のファイル
history-old = 古い記録です。外したファイルは戻りますが、新しいバージョンはそのまま残ります。いらないものは、あとで「自分のゲーム」のページが教えてくれます。
history-ai = AIによる変更
history-undo = 元に戻す

history-delete-tip = コピーを完全に消します。消すと、この変更はもう元に戻せません。
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }：{ $what }
history-delete-name = コピーを完全に消す：{ $what }


history-step-on = { $file }をオンにしました
history-step-off = { $file }をオフにしました
history-step-replaced = { $file }を入れ替えました

history-step-swapped = { $old }の代わりに{ $new }
history-step-removed = { $file }を外しました
history-step-added = { $file }を足しました



history-files = { $act ->
        [updated] アップデート
        [added] 追加
        [removed] 外した
        [off] オフ
        [on] オン
       *[changed] 変更
    }：{ $what }

history-trim = ワールド「{ $world }」の刈り込み

history-settings = Modの設定を変更：{ $n }個のファイル
history-options = ゲームの設定を変更
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = 変更：{ $what }
history-launcher = ランチャーの起動構成を変更

history-world = { $act ->
        [added] ワールド「{ $name }」を追加
        [removed] ワールド「{ $name }」を外した
       *[changed] ワールド「{ $name }」をコピーから戻した
    }

history-mixed = { $n }個のファイルを変更：{ $parts }

history-undone = 元に戻した：{ $what }



history-what-files = { $kind ->
        [mod] Mod { $n }個
        [pack] リソースパック{ $n }個
        [shader] シェーダー{ $n }個
        [plugin] プラグイン{ $n }個
       *[datapack] データパック{ $n }個
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] Mod { $n }個
        [pack] リソースパック{ $n }個
        [shader] シェーダー{ $n }個
        [plugin] プラグイン{ $n }個
       *[datapack] データパック{ $n }個
    }：{ $names }

history-what-file = { $kind ->
        [mod] Mod
        [pack] リソースパック
        [shader] シェーダー
        [plugin] プラグイン
       *[datapack] データパック
    }「{ $name }」

history-what-settings = Modの設定（{ $n }個のファイル）
history-what-options = ゲームの設定
history-what-launcher = ランチャーの起動構成

history-what-world = ワールド「{ $name }」

history-what-mixed = { $n }個のファイル（{ $parts }）

history-part-mods = Mod
history-part-packs = リソースパック
history-part-shaders = シェーダー
history-part-datapacks = データパック
history-part-plugins = プラグイン
history-part-worlds = ワールド
history-part-settings = Modの設定
history-part-options = ゲームの設定
history-part-launcher = ランチャー
history-part-other = ほかのファイル



history-undo-what = { $what }（{ $ago }）
history-undo-note = この変更のあとに増えたファイルも消えません。それもコピーに入るので、あとで元に戻せます。



history-delete-ask = コピーを完全に消しますか？（{ $size }）
    .text = Modやワールド、設定そのものは変わりません。でも、この変更はもう元に戻せなくなります。
history-delete-shared = コピーを完全に消しますか？（空くのは{ $size }）
    .text = ファイルの一部は{ $when }の記録にもあります。そちらには残るので、その記録は元に戻せます。Modやワールド、設定そのものは変わりません。でも、この変更はもう元に戻せなくなります。
history-delete-go = { common-delete-forever }

history-unfinished = 未完了：変更の途中でModiviが閉じられました。「{ history-undo }」は、もう入ったものも取り除きます。

history-bulk-hint = — チェックをつけると、いくつかをまとめて元に戻したり、コピーを消したりできます

history-bulk-undo = 元に戻す（{ $n }）
    .tip = チェックした変更を、新しいものから順に、ひとつずつ元に戻します

history-bulk-delete = コピーを消す（{ $n }）
    .tip = チェックした変更のコピーを完全に消します。消すと、これらの変更はもう元に戻せません。

history-undo-many = { $n }個の変更を元に戻しますか？
    .note = 新しいものから順に、ひとつずつ戻します。ひとつでも最後まで戻せなかったら、ファイルがまざらないように、残りはさわりません。これらの変更のあとに増えたファイルも消えません。それもコピーに入ります。

history-undo-task = 元に戻す：{ $what }

history-delete-many = { $n }個の変更のコピーを完全に消しますか？（{ $size }空きます）
    .text = Mod、ワールド、設定そのものは変わりません。でも、これらの変更はもう元に戻せなくなります。
    .shared = ファイルの一部はほかの記録にも入っています。そちらには残るので、その記録は元に戻せます。Mod、ワールド、設定そのものは変わりませんが、これらの変更はもう元に戻せなくなります。

history-newer-change = この後に再び変更されたファイルがあります。古いコピーだけを戻すと、ゲームに2つのバージョンが残ることがあります。

history-instance-limit = インスタンスはModrinth Appの一覧から消えます。もう一度元に戻しても、復元されるのはファイルだけです。

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name }を{ $from }から{ $to }に
# The game's memory in GB, before and after.
history-said-memory = ゲームのメモリを{ $from } GBから{ $to } GBに
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = { $names }の設定
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = { $name }の設定 — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = ゲームの設定 — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }：{ $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = 演算距離
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = 前のバージョンに戻しました：{ $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = 理由：{ $why }
