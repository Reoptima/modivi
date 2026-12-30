scan-profile-plain = { $mc } — modsuz

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = modsuz oyun

scan-file-not-pack = bu bir paket değil

scan-file-broken = dosya bozuk
# Temporary read failure during a scan, also shown when sharing.
scan-unread = { $file } okunamadı. Biraz sonra tekrar kontrol et.
scan-unread-short = Dosya henüz okunamadı

scan-file-not-resourcepack = bu bir kaynak paketi değil (belki içinde paketler olan bir arşivdir)

scan-file-not-shader = bu bir shader değil

scan-file-not-datapack = bu bir veri paketi değil
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = bu, Paper ve Spigot sunucuları için bir eklenti, mod değil

scan-folder-mods = modlar

scan-folder-packs = kaynak paketleri

scan-folder-shaders = shader'lar

scan-folder-datapacks = veri paketleri
scan-folder-plugins = eklentiler

scan-folder-world = “{ $world }” dünyasının veri paketleri

scan-fix-remove = Kaldır

scan-fix-remove-old = Eskisini kaldır

scan-fix-remove-name = “{ $name }” modunu kaldır

scan-fix-update = Güncelle: “{ $name }”

scan-fix-loader = { $loader } { $version } sürümüne güncelle

scan-fix-download = “{ $name }” modunu indir

scan-fix-replace = { $version } ile değiştir

scan-library-off = Modların “{ $name }” moduna ihtiyaç duyuyor. Bu mod şu anda kapalı.
scan-library-choice = “{ $mod }” için bir mod seçilemedi. Listedeki kapalı modları kontrol et.
scan-enable-changed = Mod açılamadı. Oyunu ve dosyaları tekrar kontrol et.
scan-fix-enable = “{ $name }” modunu aç
scan-fix-off = “{ $name }” modunu kapat
scan-fix-keep-on = Açık bırak

scan-fix-config-back = Eski haline döndür

scan-fix-config-reset = Ayarları sıfırla

scan-loader-new = { $loader } için yeni sürüm çıktı: { $version } (sende { $have } var). Güncellemek şart değil ama bazı yeni modlar onu ister.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = { $loader } için yeni sürüm çıktı: { $version } (sende { $have } var). Bu oyun sürümü elle ayarlanmış gibi görünüyor. İçine eklenenler kaybolmasın diye Modivi onu değiştirmez: sitedeki kurulum programı, yanına bu eklemeler olmadan yeni bir sürüm kurar. Güncellemek şart değil ama bazı yeni modlar onu ister.

scan-loader-new-other = { $loader } için yeni sürüm çıktı: { $version } (sende { $have } var). Onu { $launcher } kuruyor: oyun örneğinin ayarlarından güncelleyebilirsin. Güncellemek şart değil ama bazı yeni modlar onu ister.
scan-loader-new-server = { $loader } için yeni sürüm çıktı: { $version } (sunucuda { $have } var). Sunucuyu kurarken kullanılan kurulum programıyla güncelleyebilirsin. Güncellemek şart değil ama bazı yeni modlar onu ister.

scan-stray = “{ $folder }” klasöründe “{ $file }” duruyor — oyun bu tür dosyaları görmez. Büyük ihtimalle fazlalık.
scan-nested = “{ $mods }” içindeki “{ $folder }” klasöründe { $n } mod var — oyun “{ $mods }” içindeki klasörlerden mod yüklemez.

scan-config-broken = “{ $name }” ayarları bozuk (dosya “{ $file }”, satır { $line }). Bu yüzden oyun açılmayabilir.

scan-config-broken-file = “{ $file }” ayar dosyası bozuk (satır { $line }). Bu yüzden oyun açılmayabilir.

scan-twice = “{ $name }” iki kez kurulmuş. Oyun sadece bir kopyayı alır — eskisini kaldırmak iyi olur.

scan-not-a-mod = “{ $file }” bir moda benzemiyor — oyun onu yüklemez.

scan-not-a-mod-why = “{ $file }” bir moda benzemiyor — oyun onu yüklemez ({ $why }).

scan-wrong-loader = “{ $name }” { $wants } için yapılmış. Seçilen oyunda { $have } ile çalışmaz.
# Multiple loaders and no reliable last launch.
scan-choose-game = Modları kontrol etmek için pencerenin üstünden oyun sürümünü seç. Modivi en son hangi sürümü oynadığını belirleyemedi.

scan-server-only = “{ $name }” modu sadece sunucular için — normal oyunda hiçbir işe yaramaz.
scan-client-only = “{ $name }” bir istemci modu: sunucuda gereksiz ve sunucunun açılmasını engelleyebilir.
scan-client-skipped = “{ $name }” bir istemci modu: sunucu onu yüklemez. Zararı yok ama burada gereksiz, kaldırabilirsin.

scan-dep-missing = “{ $name }” modu için bir mod daha gerekiyor — “{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}(sürümler: { $rule })
    }, ama yok.{ $search ->
        [failed] {" "}Modrinth'te bulamadım — adıyla kendin ara.
        [unfit] {" "}Modrinth'te oyununa uygun sürüm yok.
       *[other] {""}
    }

scan-wrong-game = “{ $name }” modu başka bir oyun sürümü için yapılmış (gereken { $rule }, sende { $have } var).

scan-dep-version = “{ $name }” modu, “{ $dep }” için başka bir sürüm istiyor: gereken { $rule }, kurulu olan { $have }.{ $installer ->
        [yes] {" "}Güncellemek için { $dep } kurulum programını kullan.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = “{ $name }” yalnızca “{ $mod }” modunun başka bir sürümüyle çalışır: ona { $rule } gerekir, diğer modlara ise { $other } uyar. Onlarla birlikte açılmaz.
scan-dep-optional = “{ $name }” modu, “{ $dep }” modunun her sürümüyle çalışmıyor: uygun olan { $rule }, kurulu olan { $have }. İkisi bir aradayken oyun başlamaz.

scan-rule-or = {" "}veya{" "}

scan-breaks = “{ $name }” ve “{ $other }” birlikte çalışmaz — yapımcısı böyle yazmış. Sadece birini bırak.

scan-conflicts = “{ $name }” ve “{ $other }” birlikte iyi çalışmayabilir — yapımcısı böyle yazmış.

scan-incompatible = “{ $name }” ve “{ $other }” birlikte çalışmaz (Modrinth'te böyle yazıyor). Sadece birini bırak.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] “{ $name }” { $version }, “{ $other }” modunun { $new } sürümünde olmayan parçalarını kullanıyor.
   *[0] “{ $name }” { $version }, “{ $other }” modunun { $new } sürümünde olmayan parçalarını kullanıyor ve düzgün çalışmayabilir.
}

scan-unused-library = “{ $name }” başka modlar için bir kütüphane ama şu an hiçbir mod ona ihtiyaç duymuyor. Kaldırılabilir.

scan-bad-file = “{ $folder }” klasöründe “{ $file }” duruyor: { $problem }.

scan-datapack-format = “{ $world }” dünyasındaki “{ $name }” veri paketi başka bir oyun sürümü için yapılmış — çalışmayabilir (biçim { $lo }–{ $hi }, gereken { $want }).

scan-pack-format = { $state ->
        [on] Oyuna göre “{ $name }” kaynak paketi başka bir sürüm için yapılmış, bu yüzden oyun açılırken onu kapatır. Açık bırakabilirsin ama bazı resimler yanlış görünebilir
       *[off] “{ $name }” kaynak paketi başka bir oyun sürümü için yapılmış — bazı resimler yanlış görünebilir
    }{ $told ->
        [no] {""}
       *[yes] {" "}(biçim { $lo }–{ $hi }, gereken { $want })
    }.

scan-pack-missing = “{ $name }” kaynak paketi oyunda açık ama dosyası yok. Oyun açılırken onu listeden kendisi çıkarır.

scan-project-gone = “{ $name }” modu Modrinth'ten tamamen kaybolmuş, oysa eskiden oradaydı. Bir modda virüs bulununca böyle olabilir — ya da yapımcı kendisi silmiştir. Nedenini öğrenene kadar kaldırmak iyi olur.

scan-version-gone = “{ $name }” modunun sende olan sürümü Modrinth'ten kaldırılmış. Genelde eski sürümler böyle kaldırılır ama bazen virüslü sürümler de. Başka bir sürüm kur.

scan-unknown-origin = “{ $name }” modunun nereden geldiğini bilmiyorum: Modrinth'te böyle bir dosya yok. Kendin mi indirdin — CurseForge'dan, GitHub'dan ya da yapımcının sitesinden? O zaman sorun yok. Nereden olduğunu hatırlamıyorsan kaldır.

scan-world-lacking = “{ $name }” modu ile şurada oynandı: { $place }. Mod { $state ->
        [off] şu an kapalı
       *[missing] şu an yok
    }. Onsuz girersen, ondan gelen her şey sonsuza dek kaybolur.

scan-overlap = “{ $pack }” paketi, “{ $other }” paketindeki { $n } resmin yerine geçiyor. Bu normal — paketler böyle çalışır.

scan-keep-fits = bu sürüm yeni oyuna da uyuyor

scan-keep-likely = büyük ihtimalle böyle de açılır

scan-keep-unknown = Modrinth'te yok — yapımcının sitesinden kontrol et
