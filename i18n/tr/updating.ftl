## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Güncellenebilir
# While it is not checked which of them go in.
updating-list = Güncellemeler
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = Birlikte gerekenler
updating-held = Çakışma yüzünden güncellenemez
updating-stuck = { $what ->
        [new] Şu anda kurulamaz
       *[old] Şu anda güncellenemez
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = { $ago } çıktı
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } yerine { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = birlikte: { $names }
updating-refuses = “{ $name }” { $version } ile çalışmaz
updating-refused = “{ $name }” { $version } bu sürümle çalışmaz
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] “{ $name }” { $version }, bu modun bu sürümünde olmayan parçalarını kullanıyor
       *[0] “{ $name }” { $version }, bu modun bu sürümünde olmayan parçalarını kullanıyor ve düzgün çalışmayabilir
    }
updating-needs = { $what ->
        [new] “{ $name }” modu gerekiyor, ama şu anda kurulamaz
       *[old] “{ $name }” için yeni sürüm gerekiyor
    }
# Under a new mod that is here already.
updating-twice = zaten kurulu: “{ $name }” { $version }
updating-unread = Kontrol edilmedi: dosya okunamadı
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Tam kontrol edilmedi: dosyanın bir kısmı önceden okunamadı
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Tam kontrol edilmedi: “{ $name }” gerekiyor, o da tamamen okunamadı
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] kaynak paketi
        [shader] shader
       *[datapack] veri paketi
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = yeni mod, şunlar için gerekli: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = { $name } { $version } kur
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Bu mod sende henüz yok. Açıklaması yüklenemedi.
# Over it: a mod that is not here yet.
updating-about = Bu mod nedir: { $name }
# The title when not one can be updated.
updating-none = Şimdilik güncellenemez
updating-checking = { $what ->
        [new] Bunun diğer modlarınla çalışıp çalışmadığına bakıyorum…
       *[old] Nelerin birlikte güncellenebileceğine bakıyorum…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Bunun diğer modlarınla çalışıp çalışmadığı kontrol edilemedi: { $error }
       *[old] Nelerin güncellenebileceği kontrol edilemedi: { $error }
    }
updating-fine = { $what ->
        [new] Kontrol ettim: modların kendi yazdıklarına göre hiçbir şey bozulmaz.
       *[old] Kontrol ettim: modların kendi yazdıklarına göre güncellemeden sonra hiçbir şey bozulmaz.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] İşaretlilerin hepsi kurulursa oyun açılmaz: modların kendisinde böyle yazıyor.
       *[old] İşaretlilerin hepsi güncellenirse oyun açılmaz: modların kendisinde böyle yazıyor.
    }
# $errors: what went wrong, several joined.
updating-not-read = Dosyaların hepsi okunamadı: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Dosyalar inince hepsini baştan sona kontrol edeceğim. Sorun bulursam hiçbir şeyi değiştirmem ve sana söylerim.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = { $n ->
        [1] Bu mod da gerekiyor
       *[other] Bu modlar da gerekiyor
    }: { $names }. { $n ->
        [1] O olmadan
       *[other] Onlar olmadan
    } seçtiklerin güncellenemez, bu yüzden zaten işaretli.
updating-said-on = { $what ->
        [new] Bunlar da işaretlendi: { $names }. “{ $name }” ancak onlarla birlikte kurulabilir.
       *[old] Bunlar da işaretlendi: { $names }. “{ $name }” ancak onlarla birlikte güncellenebilir.
    }
updating-said-off = Bunların işareti de kaldırıldı: { $names }. “{ $name }” yeni sürüme geçmeden güncellenemezler.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Bunlar da işaretlendi: { $names }. “{ $name }” yalnızca bunlarla birlikte gerekiyor.
updating-said-without = { $what ->
        [new] “{ $name }” işaretli olmadan kurulamaz: { $names }. Bunların işareti de kaldırıldı.
       *[old] “{ $name }” olmadan güncellenemez: { $names }. Bunların işareti de kaldırıldı.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Bunların işareti de kaldırıldı: { $names }. Diğerleri olmadan gerekmiyor.
# The card on the right. $n: how many updates.
updating-card = Çakışma yüzünden şu anda güncellenemiyor: { $n }
    .text = Bu modların yeni sürümleri sende kurulu olanlarla çalışmıyor. Birini bile güncellersen oyun açılmaz. Çakışmayan sürümler çıkınca güncellemeyi yeniden öneririm.
# Over the mods in the way. $n: how many.
updating-blockers = Çakışan mod:
# Under such a mod. $n: how many updates.
updating-holds = engellediği güncelleme: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Açıklamasına göre uyan bir alfa sürümü var: { $version }.
       *[beta] Açıklamasına göre uyan bir beta sürümü var: { $version }.
    } Bu tür sürümleri “{ setup-title }” → “{ setup-channel-title }” bölümünden seçersen öneririm.
updating-blocker-needed = Başka modların buna ihtiyacı var, bu yüzden kapatılamaz
updating-blocker-both = { $what ->
        [new] Engel olan tek mod bu değil
       *[old] Bu güncellemeleri engelleyen tek mod bu değil
    }
# The button beside it.
updating-off = Kapat ve { $n } modu güncelle
# Under it once that was pressed, and the way back.
updating-goes-off = kapatılacak
updating-keep = Kapatma
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Şu anda güncellenemiyor: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Soldan bir moda tıkla: ne olduğu veya yenilikleri burada görünür.
       *[old] Soldan bir ada tıkla: yenilikler burada görünür.
    }
# At the bottom, beside the buttons.
updating-back = Her şey “{ history-title }” penceresinden geri alınabilir
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Yeni modlar
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = Birlikte güncellenecekler
# Under one of them, small. $names: the mods that need it.
updating-wanted = yeni sürüm şunlar için gerekli: { $names }
