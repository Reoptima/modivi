history-title = Modiviが変えたこと
history-hint = どの変更も元にもどせます。古いファイルはコピーとして残っています。
history-reading = 変えたことを読んでいます…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = 元に戻せる変更はまだありません。

history-total = コピーが使っている量：{ $size }

history-free = 空きをふやす…
    .tip = 「ディスクの空き」が開きます。1か月より古いコピーを、まとめて消せます
history-folder = コピーのフォルダーを開く


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = { $when }の記録と同じファイルがあります。ディスクには1つ分だけ置かれています

history-what-exactly = くわしく：{ $n }個のファイル
history-old = 古い記録です。はずしたファイルはもどりますが、新しいバージョンはそのまま残ります。いらないものは、あとで「自分のゲーム」のページが教えてくれます。
history-undo = 元にもどす

history-delete-tip = コピーを完全に消します。消すと、この変更はもう元にもどせません
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }：{ $what }
history-delete-name = コピーを完全に消す：{ $what }


history-step-on = { $file } をオンにしました
history-step-off = { $file } をオフにしました
history-step-replaced = { $file } を入れかえました

history-step-swapped = { $old } のかわりに { $new }
history-step-removed = { $file } をはずしました
history-step-added = { $file } を足しました



history-files = { $act ->
        [updated] 更新
        [added] 追加
        [removed] はずした
        [off] オフ
        [on] オン
       *[changed] 変更
    }：{ $what }

history-trim = ワールド「{ $world }」の刈り込み

history-settings = Modの設定を変更：{ $n }個のファイル
history-options = ゲームの設定を変更
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = 変更：{ $what }
history-launcher = ランチャーのインストールを変更

history-world = { $act ->
        [added] ワールド「{ $name }」を追加
        [removed] ワールド「{ $name }」をはずした
       *[changed] ワールド「{ $name }」をコピーからもどした
    }

history-mixed = { $n }個のファイルを変更：{ $parts }

history-undone = 元にもどした：{ $what }



history-what-files = { $kind ->
        [mod] Mod { $n }個
        [pack] リソースパック { $n }個
        [shader] シェーダー { $n }個
        [plugin] プラグイン { $n }個
       *[datapack] データパック { $n }個
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] Mod { $n }個
        [pack] リソースパック { $n }個
        [shader] シェーダー { $n }個
        [plugin] プラグイン { $n }個
       *[datapack] データパック { $n }個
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
history-what-launcher = ランチャーのインストール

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
history-undo-note = この変更のあとに増えたファイルも消えません。それもコピーに入るので、あとで元にもどせます。



history-delete-ask = コピーを完全に消しますか？（{ $size }）
    .text = Modやワールド、設定そのものは変わりません。でも、この変更はもう元にもどせなくなります。
history-delete-shared = コピーを完全に消しますか？（空くのは{ $size }）
    .text = ファイルの一部は{ $when }の記録にもあります。そちらには残るので、その記録は元にもどせます。Modやワールド、設定そのものは変わりません。でも、この変更はもう元にもどせなくなります。
history-delete-go = { common-delete-forever }

history-unfinished = 未完了: 変更の途中で Modivi が閉じられました。「元に戻す」は、もう入ったものも取り除きます。

history-bulk-hint = — チェックをつけると、いくつかをまとめて元にもどしたり、コピーを消したりできます

history-bulk-undo = 元にもどす（{ $n }）
    .tip = チェックした変更を、新しいものから順に、ひとつずつ元にもどします

history-bulk-delete = コピーを消す（{ $n }）
    .tip = チェックした変更のコピーを完全に消します。消すと、これらの変更はもう元にもどせません

history-undo-many = { $n }個の変更を元にもどしますか？
    .note = 新しいものから順に、ひとつずつもどします。ひとつでも最後までもどせなかったら、ファイルがまざらないように、残りはさわりません。これらの変更のあとに増えたファイルも消えません。それもコピーに入ります。

history-undo-task = 元にもどす：{ $what }

history-delete-many = { $n }個の変更のコピーを完全に消しますか？（{ $size }空きます）
    .text = Mod、ワールド、設定そのものは変わりません。でも、これらの変更はもう元にもどせなくなります。
    .shared = ファイルの一部はほかの記録にも入っています。そちらには残るので、その記録は元にもどせます。Mod、ワールド、設定そのものは変わりませんが、これらの変更はもう元にもどせなくなります。

history-newer-change = この後に再び変更されたファイルがあります。古いコピーだけを戻すと、ゲームに2つのバージョンが残ることがあります。

history-instance-limit = Modrinth App の一覧から削除されます。もう一度元に戻してもファイルだけが復元されます。

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } を { $from } から { $to } に
# The game's memory in GB, before and after.
history-said-memory = ゲームのメモリを { $from } GB から { $to } GB に
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = { $names }の設定
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = { $name }の設定 — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = ゲームの設定 — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }：{ $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = シミュレーション距離
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = 前のバージョンに戻しました：{ $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = 理由：{ $why }
