## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Güncellenebilir
# While it is not checked which of them go in.
updating-list = Güncellemeler
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = Birlikte gerekenler
updating-held = Çakışma yüzünden güncellenemez
updating-stuck = Şu anda güncellenemez
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [çıkalı bir gün olmadı](term-fresh), bu yüzden işaretli değil
    .ticked = [çıkalı bir gün olmadı](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } tanesi işaretsiz: [çıkalı bir gün olmadı](term-fresh)
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [{ $ago } çıktı](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } yerine { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = birlikte: { $names }
updating-refuses = “{ $name }” { $version } ile çalışmaz
updating-refused = “{ $name }” { $version } bu sürümle çalışmaz
updating-needs = “{ $name }” için yeni sürüm gerekiyor
updating-unread = Kontrol edilmedi: yeni sürüm okunamadı
# The title when not one can be updated.
updating-none = Şimdilik güncellenemez
updating-checking = Nelerin birlikte güncellenebileceğine bakıyorum…
# $error: what went wrong.
updating-failed = Nelerin güncellenebileceği kontrol edilemedi: { $error }
updating-fine = Kontrol ettim: modların kendi yazdıklarına göre güncellemeden sonra hiçbir şey bozulmaz.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = İşaretlilerin hepsi güncellenirse oyun açılmaz: modların kendisinde böyle yazıyor.
# $errors: what went wrong, several joined.
updating-not-read = Yeni sürümlerin hepsi okunamadı: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Bunlar da gerekiyor: { $names }. Onlar olmadan seçtiklerin güncellenemez, bu yüzden zaten işaretli.
updating-said-on = Bunlar da işaretlendi: { $names }. “{ $name }” ancak onlarla birlikte güncellenebilir.
updating-said-off = Bunların işareti de kaldırıldı: { $names }. “{ $name }” yeni sürüme geçmeden güncellenemezler.
# The card on the right. $n: how many updates.
updating-card = Çakışma yüzünden şu anda güncellenemiyor: { $n }
    .text = Bu modların yeni sürümleri sende kurulu olanlarla çalışmıyor. Birini bile güncellersen oyun açılmaz. Çakışmayan sürümler çıkınca güncellemeyi yeniden öneririm.
# Over the mods in the way. $n: how many.
updating-blockers = Çakışan mod:
# Under such a mod. $n: how many updates.
updating-holds = engellediği güncelleme: { $n }
updating-blocker-needed = Başka modların buna ihtiyacı var, bu yüzden kapatılamaz
updating-blocker-both = Bu güncellemeleri engelleyen tek mod bu değil
# The button beside it.
updating-off = Kapat ve { $n } modu güncelle
# Under it once that was pressed, and the way back.
updating-goes-off = kapatılacak
updating-keep = Kapatma
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Şu anda güncellenemiyor: { $n }
# On the right until a mod is picked.
updating-pick = Soldan bir moda tıkla: yenilikleri burada görünür.
# At the bottom, beside the buttons.
updating-back = Her şey “{ history-title }” penceresinden geri alınabilir
