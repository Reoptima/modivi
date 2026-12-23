## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = アップデートできます
# While it is not checked which of them go in.
updating-list = アップデート
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = いっしょに必要なもの
updating-held = ぶつかるのでアップデートできません
updating-stuck = 今はアップデートできません
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [公開から1日たっていない](term-fresh)ので、チェックを外してあります
    .ticked = [公開から1日たっていません](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n }個はチェックなし：[公開から1日たっていません](term-fresh)
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [公開：{ $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } から { $to } へ
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = いっしょに：{ $names }
updating-refuses = 「{ $name }」{ $version } とはいっしょに動きません
updating-refused = 「{ $name }」{ $version } は、このバージョンでは動きません
updating-needs = 「{ $name }」の新しいバージョンが必要です
updating-unread = 未チェック：新しいバージョンを読めませんでした
# The title when not one can be updated.
updating-none = 今はアップデートできません
updating-checking = どれをいっしょにアップデートできるか、チェックしています…
# $error: what went wrong.
updating-failed = アップデートできるかどうか、チェックできませんでした：{ $error }
updating-fine = チェックしました。Modたちが自分で書いていることを見るかぎり、アップデートしてもこわれるものはありません。
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = チェックしたものをぜんぶアップデートすると、ゲームが始まりません。Modにそう書いてあります。
# $errors: what went wrong, several joined.
updating-not-read = 新しいバージョンのうち、読めなかったものがあります：{ $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = これも必要です：{ $names }。ないと、選んだものをアップデートできないので、チェックを入れてあります。
updating-said-on = これにもチェックを入れました：{ $names }。「{ $name }」は、いっしょでないとアップデートできません。
updating-said-off = これのチェックも外しました：{ $names }。「{ $name }」の新しいバージョンがないと、アップデートできません。
# The card on the right. $n: how many updates.
updating-card = ぶつかるので今はアップデートできません：{ $n }個
    .text = このModたちの新しいバージョンは、今入っているものといっしょに動きません。1つでもアップデートすると、ゲームが始まりません。ぶつからないバージョンが出たら、またお知らせします。
# Over the mods in the way. $n: how many.
updating-blockers = ぶつかっているMod：
# Under such a mod. $n: how many updates.
updating-holds = 止めているアップデート：{ $n }個
updating-blocker-needed = ほかのModに必要なので、オフにできません
updating-blocker-both = このアップデートを止めているのは、このModだけではありません
# The button beside it.
updating-off = オフにして{ $n }個アップデート
# Under it once that was pressed, and the way back.
updating-goes-off = オフになります
updating-keep = オフにしない
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = 今はアップデートできません：{ $n }個
# On the right until a mod is picked.
updating-pick = 左のModを押すと、新しいところがここに出ます。
# At the bottom, beside the buttons.
updating-back = 「{ history-title }」でぜんぶ元にもどせます
