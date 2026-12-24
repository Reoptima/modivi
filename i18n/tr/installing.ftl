# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = “{ $name }” yüklensin mi?
# The button when something is updated too.
installing-and-update = Yükle ve güncelle
# The check is switched off, or did not work out.
installing-unchecked = Bunun modlarınla çalışıp çalışmadığını ve yanında başka ne yükleneceğini kontrol etmedim.
# $list: a mod and why, several joined.
installing-lost = Yüklenemez: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = { $names } yüklenmesini engelliyor
# The button under it. $name: the mod in the way.
installing-off = { $name } modunu kapat ve yükle
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Hiçbir şeyi değiştirmeyi gerektirmeyen bir sürüm arıyorum…
# Under that version's name, small.
installing-other = modlarına uyuyor: hiçbir şeyi güncellemek ya da kapatmak gerekmiyor
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] çıkış tarihi: { $date }
       *[other] çıkış tarihi: { $date } { $year }
    }
installing-other-take = Bu sürümü al
# $n: how many versions were looked at.
installing-other-none = Modun başka sürümlerine de baktım ({ $n }): her şey olduğu gibi kalırsa hiçbiri uymuyor.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Modların değişmesin diye bu sürüm seçildi.
installing-other-back = Önceki sürüme dön
