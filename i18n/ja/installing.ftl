# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = 「{ $name }」をインストールしますか？
# The button when something is updated too.
installing-and-update = インストールして更新
# The check is switched off, or did not work out.
installing-unchecked = 今あるModといっしょに動くか、ほかに何が入るかは、チェックしていません。
# $list: a mod and why, several joined.
installing-lost = 入れられません：{ $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = { $names } を入れるじゃまをしています
# The button under it. $name: the mod in the way.
installing-off = { $name } をオフにして入れる
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = 何も変えなくてよいバージョンを探しています…
# Under that version's name, small.
installing-other = 今のModに合います。何も更新したりオフにしたりする必要はありません
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] 公開日: { $date }
       *[other] 公開日: { $year }年{ $date }
    }
installing-other-take = このバージョンにする
# $n: how many versions were looked at.
installing-other-none = このModのほかのバージョンも調べました（{ $n }）。今のままで入れられるものはありませんでした。
# In the question about that version, and the button back to the one there was before.
installing-other-picked = 今のModを変えずにすむように、このバージョンを選びました。
installing-other-back = 前のバージョンに戻る
