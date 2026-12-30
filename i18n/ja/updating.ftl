## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = アップデートできます
# While it is not checked which of them go in.
updating-list = アップデート
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = 一緒に必要なもの
updating-held = 競合のためアップデートできません
updating-stuck = { $what ->
        [new] 今は入れられません
       *[old] 今はアップデートできません
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = 公開：{ $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from }から{ $to }へ
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = 一緒に：{ $names }
updating-refuses = 「{ $name }」{ $version }とは一緒に動きません
updating-refused = 「{ $name }」{ $version }は、このバージョンでは動きません
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] 「{ $name }」{ $version } が、このバージョンにはない部分を使っています
       *[0] 「{ $name }」{ $version } が、このバージョンにはない部分を使っているため、正しく動かないことがあります
    }
updating-needs = { $what ->
        [new] 「{ $name }」が必要ですが、今は入れられません
       *[old] 「{ $name }」の新しいバージョンが必要です
    }
# Under a new mod that is here already.
updating-twice = もう入っています：「{ $name }」{ $version }
updating-unread = 未チェック：ファイルを読めませんでした
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = チェックは途中まで：ファイルの一部を先に読めませんでした
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = チェックは途中まで：必要な「{ $name }」を最後まで読めていません
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] リソースパック
        [shader] シェーダー
       *[datapack] データパック
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = 新しいMod。これに必要：{ $names }
# The same mod as a screen reader says its tick.
updating-new-line = { $name } { $version }を入れる
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = このModはまだ入っていません。説明は読み込めませんでした。
# Over it: a mod that is not here yet.
updating-about = どんなMod：{ $name }
# The title when not one can be updated.
updating-none = 今はアップデートできません
updating-checking = { $what ->
        [new] ほかのModと一緒に動くか、チェックしています…
       *[old] どれを一緒にアップデートできるか、チェックしています…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] ほかのModと一緒に動くかどうか、チェックできませんでした：{ $error }
       *[old] アップデートできるかどうか、チェックできませんでした：{ $error }
    }
updating-fine = { $what ->
        [new] チェックしました。Mod自身の記載を見るかぎり、壊れるものはありません。
       *[old] チェックしました。Mod自身の記載を見るかぎり、アップデートしても壊れるものはありません。
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] チェックしたものをすべて入れると、ゲームが始まりません。Modにそう書いてあります。
       *[old] チェックしたものをすべてアップデートすると、ゲームが始まりません。Modにそう書いてあります。
    }
# $errors: what went wrong, several joined.
updating-not-read = 読めなかったファイルがあります：{ $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = ダウンロードしたら、ファイルをすべてチェックします。問題が見つかったら、何も入れ替えずにお知らせします。
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = これも必要です：{ $names }。ないと、選んだものをアップデートできないので、チェックを入れてあります。
updating-said-on = { $what ->
        [new] これにもチェックを入れました：{ $names }。「{ $name }」は、一緒でないと入れられません。
       *[old] これにもチェックを入れました：{ $names }。「{ $name }」は、一緒でないとアップデートできません。
    }
updating-said-off = これのチェックも外しました：{ $names }。「{ $name }」の新しいバージョンがないと、アップデートできません。
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = これにもチェックを入れました：{ $names }。「{ $name }」は、これと一緒のときだけ必要です。
updating-said-without = { $what ->
        [new] 「{ $name }」にチェックがないと入れられません：{ $names }。こちらのチェックも外しました。
       *[old] 「{ $name }」がないとアップデートできません：{ $names }。こちらのチェックも外しました。
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = これのチェックも外しました：{ $names }。ほかがなければ必要ありません。
# The card on the right. $n: how many updates.
updating-card = 競合のため、今はアップデートできません：{ $n }個
    .text = これらのModの新しいバージョンは、今入っているものと一緒に動きません。1つでもアップデートすると、ゲームが始まりません。競合しないバージョンが出たら、またお知らせします。
# Over the mods in the way. $n: how many.
updating-blockers = 競合しているMod：
# Under such a mod. $n: how many updates.
updating-holds = 止めているアップデート：{ $n }個
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] アルファ版 { $version } があり、説明によれば合います。
       *[beta] ベータ版 { $version } があり、説明によれば合います。
    } このようなバージョンは、「{ setup-title }」→「{ setup-channel-title }」で選ぶと提案します。
updating-blocker-needed = ほかのModに必要なので、オフにできません
updating-blocker-both = { $what ->
        [new] じゃましているModは、これだけではありません
       *[old] このアップデートを止めているのは、このModだけではありません
    }
# The button beside it.
updating-off = オフにして{ $n }個アップデート
# Under it once that was pressed, and the way back.
updating-goes-off = オフになります
updating-keep = オフにしない
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = 今はアップデートできません：{ $n }個
# On the right until one is picked.
updating-pick = { $what ->
        [new] 左のModをクリックすると、どんなModか、何が新しいかがここに出ます。
       *[old] 左の名前を押すと、新しいところがここに出ます。
    }
# At the bottom, beside the buttons.
updating-back = 「{ history-title }」ですべて元に戻せます
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = 新しいMod
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = 一緒にアップデートするもの
# Under one of them, small. $names: the mods that need it.
updating-wanted = 新しいバージョンがこれに必要：{ $names }
