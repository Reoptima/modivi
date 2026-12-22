# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Bu sürümde sabitle
care-pin-tip = Böylece “Hepsini güncelle” bu dosyaya dokunmaz ve güncelleme işareti çıkmaz. Kendin her zaman güncelleyebilirsin.
care-pin-on = Sabitlendi: “Hepsini güncelle” buna dokunmaz.
care-pin-held = { $version } sürümü çıktı ama dosya sabitlendiği için kendi kendine güncellenmeyecek.
care-pin-update = Yine de güncelle
care-pin-update-tip = Sabit kalır, artık yeni sürümde.
care-pin-mark = Sabitlendi: “Hepsini güncelle” buna dokunmaz
care-pin-mark-held = Sabitlendi. Yeni sürüm: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = “{ $a }” ve “{ $b }” birlikte çalışmaz: ikisi de oyunun dünyayı çizme şeklini değiştiriyor. Oyun açılmayabilir ya da çökebilir.
care-known-shaders = “{ $a }” ve “{ $b }” birlikte çalışmaz: ikisi de shader ekliyor ve birbirini bozuyor. Oyun açılmayabilir ya da çökebilir.
care-known-replaced = “{ $b }”, “{ $a }” modunun yaptığı her şeyi zaten yapıyor; birlikte birbirlerini bozuyorlar.
care-known-fix = “{ $name }” modunu kapat

## Abandoned mods
care-stale = “{ $name }” uzun süredir güncellenmedi: son değişikliği { $years ->
        [1] bir yıldan
       *[other] { $years } yıldan
    } daha eski ve Modrinth'te { $mc } için sürümü yok. Çalıştığı sürece sorun yok.
care-archived = Yapımcıları artık “{ $name }” modunu geliştirmiyor: Modrinth'te arşivlenmiş. Çalıştığı sürece sorun yok.
care-stale-home = { care-stale } Benzer modlar onun sayfasında.
care-archived-home = { care-archived } Benzer modlar onun sayfasında.
care-similar = Benzer modlar
care-similar-wait = Benzer modlar aranıyor…
care-similar-none = Oyunun için benzer mod bulunamadı.
care-similar-error = Benzer modlar aranamadı: { $error }
care-similar-tip = Bu modun sayfasını aç
care-similar-line = { $author } · { $count } indirme · { $about }
