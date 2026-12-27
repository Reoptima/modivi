versions-title = “{ $name }” sürümleri

versions-hint = Bir sürüme tıkla, içinde neler yeni gör. Yenisi sorun çıkarırsa öncekine dönebilirsin.
    .new = Neyin yeni olduğunu görmek için bir sürüme tıkla. “Öneririm”, “{ catalog-install }” düğmesinin kurduğu sürümdür.

versions-changes = { $version } sürümündeki değişiklikler
versions-author = Yazarın notlarından
versions-pending = Modivi değiştirmeden önce dosyayı ve etkin modları kontrol edecek.
versions-choose = { $version } seç…
versions-loading = Hangi sürümlerin olduğuna bakıyorum…

versions-failed = Olmadı: { $error }

versions-none = Modrinth'te oyununa uygun bir sürüm yok.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Kontrol sorun bulmasa bile bazı modlar eski sürümle çalışmayabilir.
versions-unknown-file = “{ $name }” Modrinth üzerinden doğrulanamadı. Bu kontrol olmadan mod değiştirilemez.
versions-unchecked = Uyumluluk doğrulanamadı. Modrinth bağlantısını, oyun sürümünü, mod çeşidini ve güncelleme kanalını kontrol et. Dosya değiştirilmedi.
versions-changed = Oyun veya dosyalar değişti. Tekrar kontrol et ve sürümü yeniden seç.
versions-requires = { $what ->
        [version] “{ $name }” için “{ $mod }” modunun tam olarak { $version } sürümü gerekiyor.
        [other] “{ $name }” için “{ $mod }” modunun belirli bir sürümü gerekiyor. Hangisi olduğu öğrenilemedi.
        [mod] “{ $name }” için “{ $mod }” modu gerekiyor, ama açık modlar arasında yok.
       *[nothing] “{ $name }” için Modrinth'ten bir mod daha gerekiyor. Adı öğrenilemedi.
    }

versions-newer = Seninkinden yeni · { $n }

versions-now = Şu an kurulu

versions-older = Daha eski

versions-beta = beta
    .tip = Deneme sürümü: yapımcısı hâlâ deniyor, sorun çıkarabilir.

versions-alpha = alfa
    .tip = Erken deneme sürümü: yapımcısı denemeye yeni başladı, sık sık sorun çıkarabilir.

versions-row = { $version }{ $tag }, { $date }

versions-brings = { $version } sürümüne güncellersen gelen yenilikler

versions-takes = { $version } sürümüne dönersen kaybolanlar

versions-own = { $version } sürümündeki yenilikler

versions-is-now = Şu an bu sürüm kurulu

versions-update = { $version } sürümüne güncelle

versions-back = { $version } sürümüne dön…
    .tip = Şu an kurulu olan yedeğe gider; onu “{ history-title }” bölümünden geri getirebilirsin

versions-pin = Sabitle, “Hepsini güncelle” ona dokunmasın

versions-all = Oyunun için

versions-variants = { $n } çeşit

versions-advised = öneririm

versions-variant = Çeşit
    .pick = Bu sürümün birkaç dosyası var. Hangisini kuracağını seç: Modivi hangisine ihtiyacın olduğunu bilemez.
    .switch = “{ $variant }” çeşidini kur

versions-install = Bu sürümü kur

versions-hold = Kendiliğinden güncellenmesin
    .tip = { care-pin-tip } { care-pin-update-tip }
