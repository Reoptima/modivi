pages-remove = Kaldır

pages-switch-on = Aç
    .tip = Yeniden aç. Dosya hiçbir yere gitmedi — sadece yine çalışacak.

pages-switch-off = Kapat
    .tip = Dosyayı silmeden kapat. Aynı anahtarla geri açılır.

pages-other-versions = Diğer sürümler

pages-update = Güncelle{ $tag }

pages-new-version-tip = Yeni sürüm: { $version }

pages-try-off-tip = Silmeden kapatırım. Çökme kaybolursa sorun ondadır. Tek düğmeyle geri açılır.

pages-pill-off = kapalı

pages-pill-gone = Modrinth'ten kaldırıldı

pages-pill-unknown = Modrinth'ten değil

pages-opens-in-browser = Tarayıcıda açılır

pages-tab-mods = Modlar

pages-tab-mods-about = Modlar oyuna yeni şeyler katar. Bir moda tıkla, resimli ve açıklamalı sayfası açılsın.

pages-tab-libraries = Kütüphaneler

pages-tab-libraries-about = Kütüphaneler: kendileri bir şey eklemez ama onlar olmadan diğer modlar çalışmaz.

pages-tab-packs = Kaynak paketleri

pages-tab-packs-about = Resimleri ve sesleri değiştirir. Şu an oyunda açık olanların sağında yeşil anahtar var.

pages-tab-shaders = Shader'lar

pages-tab-shaders-about = Güzel ışık ve gölge yapar (Iris modu gerekir). Aynı anda sadece biri açık olabilir.

pages-tab-datapacks = Veri paketleri

pages-tab-datapacks-about = Dünyaların içinde yaşar — her dünyanın kendi paketleri var. Oyunun içinde açılır (dünya oluştururken ya da /datapack komutuyla).

pages-tab-crashes-about = Çökme raporlarını incelerim: ne bozuldu, hangi modlar karıştı, ne denenebilir. Aynı çökmeler bir arada toplanır.

pages-tab-upgrade = Yeni oyun sürümü

pages-tab-upgrade-about = Minecraft'ı güncelleyecek misin? Yeni sürüm için hangi modların çıktığına önceden bak — hazır olunca tek düğmeyle geç.

pages-state-errors = Oyun açılmayabilir

pages-state-errors-text = { $n } sorun bulundu. { $how ->
        [all] { $n ->
            [1] Sağında bir düğme var — düğme sorunu çözer.
           *[other] Her birinin sağında bir düğme var — düğme sorunu çözer.
        }
        [off] Her birinin sağında bir düğme var. Modivi'nin kendi çözemediğini düğme kapatır: mod yerinde kalır, sonra yeniden açabilirsin.
       *[some] Sağında düğme olan sorunu düğme çözer. Diğerlerinde ne yapılacağı sorunun kendisinde yazıyor.
    }

pages-state-crashed = Oyun yakın zamanda çöktü

pages-state-crashed-text = “Çökmeler” bölümüne bak: orada ne bozuldu, kim karıştı ve ne denenebilir yazıyor.

pages-state-warns = Düzeltilecek şeyler var

pages-state-warns-text = { $how ->
        [some] Oyun büyük ihtimalle açılır ama bazı şeyleri düzeltmek iyi olur.
       *[other] Oyun büyük ihtimalle açılır ama bazı şeyleri düzeltmek iyi olur: aşağıdaki her sorunun bir düğmesi var.
    }
pages-off-tip = Modivi bunu kendisi çözemez. Mod kapanır, dosyası yerinde kalır: “{ main-nav-build }” bölümündeki anahtarıyla yeniden açabilirsin.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Oyun bulunamadı
pages-state-missing-text = Başlatıcıda bir Minecraft sürümü seç ve en az bir kez çalıştır.
pages-state-ok = Oyun için her şey hazır

pages-state-ok-text = Oyun sürprizsiz açılmalı.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Normal Minecraft açılacak: modlar klasörde kalır ama çalışmaz.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Bozuk dosya yok. Modivi, Minecraft 1.12 ve daha eski sürümlerin modlarında neyin eksik olduğunu bilmez: bu, modların içinde her zaman yazmaz.

pages-home-play = Oyna

pages-home-play-anyway = Yine de oyna

pages-home-fix-all = Hepsini düzelt
    .tip = Sabitlenmiş modları ve sıradaki değişiklikleri atlayıp mevcut düzeltmeleri uygulayacağım.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Düzelt

pages-home-crash-look = Çökmeyi incele

pages-home-todo = Yapılacaklar

pages-home-crash = Oyun çöktü: { $when }
    .text = İnceleme hazır: ne bozuldu ve ne denenebilir.
    .button = İncele

pages-ups-new = Yeni sürümler çıktı: { $n }
    .text = Güncellemeden önce hangilerinin diğer modlarla çalıştığını kontrol ederim.
    .button = Kontrol et ve güncelle
pages-ups-can = { $kind ->
        [mods] { $n } mod güncellenebilir
        [packs] { $n } kaynak paketi güncellenebilir
        [shaders] { $n } shader güncellenebilir
        [datapacks] { $n } veri paketi güncellenebilir
       *[files] { $n } dosya güncellenebilir
    }
    .text = { $held ->
        [0] Şart değil. Güncellemeden önce neyin yenilendiğini gösteririm.
       *[other] { $held } yeni sürüm daha var, ama şimdilik diğer modlarla çalışmıyor.
    }
    .button = Güncelle ({ $n })
pages-ups-held = Şimdilik uymayan yeni sürümler: { $n }
    .text = Diğer modlarınla çalışmıyorlar. Yeni bir şey çıkınca yine kontrol ederim.
    .button = Neden?
    .tip = Hangi modların engel olduğunu ve ne yapabileceğini gösteririm
pages-ups-look = Bak
pages-held = Yeni sürüm şimdilik uymuyor
    .tip = { $version } sürümü diğer modlarınla çalışmıyor. Tıkla, nedenini göstereyim.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $all } güncellemeden { $n } tanesi seçili
    .text = Güncellemeden önce neyin yenilendiğini gösteririm.
    .button = Seçilenleri güncelle ({ $n })

pages-home-worlds = Dünyaların
    .about = Her dünya hangi modlara ihtiyacı olduğunu hatırlar
    .folder = Dünya klasörü: “{ $folder }”

pages-home-played = { $when } oynandı

pages-home-world-open = Düzenle / kontrol et
pages-home-world-ok = Tüm modlar yerinde
    .tip = Bu dünyada oynarken kullanılan tüm modlar kurulu ve açık.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Mod gerekiyor
    .tip = Bu dünyaya modsuz girme: modlardan gelen her şey orada kaybolur. Önce yukarıdan modlu bir oyun sürümü seç.

pages-home-world-lacking = { $n } mod eksik
    .tip = Şimdilik bu dünyaya girme: bu modlardan gelen her şey orada kaybolur. Gerekenler: { $names }. Bunu düzeltecek düğme yukarıda, “Yapılacaklar”da.

pages-home-last = { $what } — { $when }

pages-home-undo = Geri al
    .tip = Eski haline döndür. Önce tam olarak neyin geri geleceğini gösteririm.

pages-home-history = Tüm geçmiş

pages-build-about = { $game } oyununda kurulu her şey

pages-build-add = Yenisini ekle
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Dosyadan mod…
    .tip = Kendi modunu bir .jar dosyasından kurarım — örneğin yapımcının sitesinden indirdiğin bir dosyadan. Önce kontrol eder, sonra sorarım. Dosyayı pencereye sürükleyebilirsin de.
pages-build-file-pack = Dosyadan kaynak paketi…
    .tip = Bir .zip dosyasından kaynak paketi kurarım — örneğin yapımcının sitesinden indirdiğin bir dosyadan. Kendi dosyan yerinde kalır. Dosyayı pencereye sürükleyebilirsin de.
pages-build-file-shader = Dosyadan shader…
    .tip = Bir .zip dosyasından shader kurarım — örneğin yapımcının sitesinden indirdiğin bir dosyadan. Kendi dosyan yerinde kalır. Dosyayı pencereye sürükleyebilirsin de.

pages-show-updates-n = Güncellemesi olanlar · { $n }

pages-update-all = Hepsini güncelle ({ $n })
    .tip = Bu sekmedeki etkin dosyaları güncelleyeceğim. Önce yenilikleri göstereceğim.

pages-libraries-fold = Kütüphaneler · { $n }
    .show = Göster
    .hide = Gizle

pages-notes = Sadece bilgi için: dokunmasan da olur

pages-notes-hint = Kaldırmak istediklerini işaretle: birkaçını birden seçebilirsin

pages-notes-unused = Gereksiz kütüphaneler
    .count = { $n } gereksiz kütüphane
    .why = Başka modlar içindir ama şu an hiçbir mod onları kullanmıyor. Kaldırılabilir.

pages-notes-unknown = Modrinth'ten olmayan modlar
    .count = Modrinth'ten olmayan { $n } mod
    .why = Kendin mi indirdin — CurseForge'dan, GitHub'dan ya da yapımcının sitesinden? O zaman sorun yok. Nereden olduğunu hatırlamıyorsan kaldır.

pages-notes-old = Uzun süredir güncellenmeyenler
    .count = uzun süredir güncellenmeyen { $n } mod
    .why = Çalıştıkları sürece sorun yok. Çalışmaz olurlarsa “{ care-similar }” düğmesi yerine geçecek bir mod bulmana yardım eder.

pages-notes-rest = Diğerleri
    .count = { $alone ->
        [yes] { $n } not
       *[no] ve { $n } not daha
    }

pages-notes-years = { $years ->
        [1] Bir yıldan
       *[other] { $years } yıldan
    } daha eski

pages-notes-archived = Yapımcıları artık geliştirmiyor

pages-notes-folder = “{ $mods }” klasörünün içindeki “{ $folder }” klasörü
    .why = İçinde { $n } mod var: oyun alt klasörlerden mod yüklemez

pages-notes-loader = { $loader } { $version } çıktı
    .why = Sende { $have } var.{ $how ->
        [launcher] {" "}Onu { $launcher } kuruyor: oyun örneğinin ayarlarından güncelleyebilirsin.
        [own] {" "}Bu oyun sürümü elle ayarlanmış gibi görünüyor, bu yüzden Modivi onu değiştirmez: kurulum programı, yanına buradaki eklemeler olmadan yeni bir sürüm kurar.
       *[here] {""}
    } Güncellemek şart değil ama bazı yeni modlar onu ister

pages-notes-format = { $kind ->
        [data] “{ $world }” dünyasının veri paketi, başka bir oyun sürümü için: çalışmayabilir. Şu an kapalı
       *[pack] Başka bir oyun sürümü için: bazı resimler yanlış görünebilir. Şu an kapalı
    }

pages-notes-over = “{ $other }” paketindeki { $n } resmin yerine geçiyor. Bu normal — paketler böyle çalışır

pages-notes-server = Sadece sunucular için: normal oyunda hiçbir işe yaramaz
pages-notes-clash = “{ $other }” ile birlikte iyi çalışmayabilir — ikisinden birinin yapımcısı böyle yazmış
pages-notes-stray = “{ $folder }” klasöründe duruyor. Oyunun ona ihtiyacı yok, zararı da yok
pages-notes-gone = Oyunda açık ama dosyası yok. Oyun açılırken onu listeden kendisi çıkarır

pages-notes-similar-tip = Modun sayfasını benzer modların olduğu yerde açarım

pages-remove-tip = { $n ->
    [1] Dosya silinmez — “{ history-title }”nden geri getirebilirsin
   *[other] Dosyalar silinmez — “{ history-title }”nden geri getirebilirsin
}

pages-issue-mod-page = Modun sitesi

pages-issue-mod-page-tip = Modun dosyasında yazan siteyi tarayıcıda açarım:
    { $url }

pages-issue-loader-site = { $loader } sitesi

pages-issue-loader-site-tip = Tarayıcıda { $loader } sitesini açarım. Oradan kurulum programını indir, çalıştır ve { $place ->
        [server] { common-install-server } düğmesini, sonra bu sunucunun klasörünü seç. Kurulum programı klasörün boş olmadığını söyler: sorun değil
       *[game] { common-install-client } düğmesini seç
    }. Modların yerinde kalır.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Tarayıcıda { $loader } sitesini açarım. Oradan kurulum programını indir ve çalıştır: yeni sürüm başlatıcıda bunun yanında görünür. Modların yerinde kalır.
    { $url }

pages-search-hint = { $tab ->
    [packs] Kaynak paketlerinde ara ({ $keys })
    [shaders] Shader'larda ara ({ $keys })
    [datapacks] Veri paketlerinde ara ({ $keys })
   *[mods] Modlarda ara ({ $keys })
}
pages-found = { $all } taneden { $shown } tanesi gösteriliyor
pages-found-layout = { $all } taneden { $shown } tanesi gösteriliyor. Galiba başka bir klavye düzeni açıktı: “{ $query }” arıyorum.

pages-show-all = Hepsi

pages-show-updates = Güncellemesi olanlar

pages-show-off = Kapalı olanlar

pages-show-unknown = Modrinth'ten olmayanlar

pages-mismatch = Bir mod başka bir Minecraft sürümü gerektiriyor.
pages-clash = İki mod birlikte çalışmıyor.
pages-separate = Normal güncelleme. { $name } sorunu çözülmeyecek.
pages-problems = Sorunlu
pages-no-problems = Sorun bulunamadı
pages-sort-problems = Önce sorunlar
pages-review = İncele
pages-later = Daha sonra
pages-sort-name = Ada göre

pages-sort-newest = Yeniler üstte

pages-sort-biggest = Büyükler üstte
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Görünüm

pages-view-list = Düz liste

pages-view-series = Seriler ve eklentiler

pages-view-authors = Yapımcılara göre

pages-view-categories = Kategorilere göre

pages-bulk-hint = — birkaçını birden açmak, kapatmak ya da güncellemek için kutucukları işaretle

pages-bulk-update = Güncelle ({ $n })

pages-empty-none = { $tab ->
    [packs] Henüz kaynak paketi yok
    [shaders] Henüz shader yok
    [datapacks] Henüz veri paketi yok
   *[mods] Henüz mod yok
}
pages-empty-find = { $tab ->
    [packs] Kaynak paketi bul
    [shaders] Shader bul
    [datapacks] Veri paketi bul
   *[mods] Mod bul
}
pages-empty-found = { $tab ->
    [packs] “{ $query }” ile eşleşen kaynak paketi yok
    [shaders] “{ $query }” ile eşleşen shader yok
    [datapacks] “{ $query }” ile eşleşen veri paketi yok
   *[mods] “{ $query }” ile eşleşen mod yok
}
    .text = Nasıl yazıldığını kontrol et ya da Modrinth'te yeni bir şey ara.
pages-empty-found-in = { $tab ->
    [packs] “{ $filter }” içinde “{ $query }” ile eşleşen kaynak paketi yok
    [shaders] “{ $filter }” içinde “{ $query }” ile eşleşen shader yok
    [datapacks] “{ $filter }” içinde “{ $query }” ile eşleşen veri paketi yok
   *[mods] “{ $filter }” içinde “{ $query }” ile eşleşen mod yok
}
pages-empty-show = { $show ->
    [updates] Güncelleme yok: burada her şey güncel
    [off] Kapalı bir şey yok: burada her şey açık
   *[unknown] Buradaki her şey Modrinth'te var
}
pages-empty-show-all = Hepsini göster
pages-empty-all = { $tab ->
    [packs] Tüm kaynak paketlerinde ara ({ $n })
    [shaders] Tüm shader'larda ara ({ $n })
    [datapacks] Tüm veri paketlerinde ara ({ $n })
   *[mods] Tüm modlarda ara ({ $n })
}
pages-empty-clear = Aramayı temizle
pages-empty-catalog = Modrinth'te “{ $query }” ara

pages-group-world = “{ $name }” dünyası

pages-group-series = “{ $name }” serisi

pages-group-addons = “{ $name }” ve eklentileri

pages-group-other-authors = Diğer yapımcılar

pages-group-no-category = Kategorisiz

pages-group-alone = Tek başına olanlar

pages-row-spare = fazla kopya: yanında { $version } var — oyun sadece birini alır
pages-row-not-mod = bir moda benzemiyor — oyun onu yüklemez
pages-row-not-mod-why = bir moda benzemiyor — oyun onu yüklemez ({ $why })

pages-row-unused = şu an hiçbir modun ihtiyacı yok

pages-row-needed = şunlar için gerekli: { $names }

pages-row-remove-tip = Yedeğe taşırım — “{ history-title }”nden geri getirebilirsin
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = Hiç çökme olmadı

pages-crashes-none-text = Oyun çökerse burada ne bozulduğu, hangi modların karıştığı ve ne denenebileceği görünür.

pages-crashes-calm = Şu an her şey sakin

pages-crashes-calm-text = Son çökmeler bir daha tekrarlanmadı. Aşağıda, her ihtimale karşı, o zaman ne olduğu var.

pages-crashes-fresh = Oyun yakın zamanda çöktü: { $n } neden

pages-crashes-fresh-text = Aynı çökmeler bir arada toplanır. Her birinde: ne bozuldu, hangi modlar karıştı ve ne denenebilir.

pages-crashes-old = Eski çökmeler — bir daha tekrarlanmadı ({ $n })
pages-crashes-new = Oyun çöktü. Ne bozulduğu ve ne denenebileceği “{ main-nav-crashes }” bölümünde.
pages-crashes-new-startup = Oyun açılmadı. Nedeni ve ne yapılabileceği “{ main-nav-crashes }” bölümünde.

pages-crash-report = Oyun çöktü{ $n ->
        [1] {""}
       *[other] {" "}({ $n } kez)
    }

pages-crash-startup = Oyun açılmadı{ $n ->
        [1] {""}
       *[other] {" "}({ $n } kez)
    }

pages-crash-driver = Ekran kartı sürücüsü bozuldu{ $n ->
        [1] {""}
       *[other] {" "}({ $n } kez)
    }

pages-crash-memory-out = Bilgisayarın belleği yetmedi{ $n ->
        [1] {""}
       *[other] {" "}({ $n } kez)
    }

pages-crash-open-log = Günlüğü aç

pages-crash-open-report = Raporu aç

pages-crash-open-tip = Not Defteri'nde açılır

pages-crash-open-gz-tip = Dosyayı klasörde gösteririm: sıkıştırılmış

pages-crash-where = Nerede bozuldu: { $kind ->
        [block] blok
        [mob] canlı
        [item] eşya
       *[picture] resim
    } “{ $name }”

pages-crash-suspects = Kim karıştı

pages-crash-pack = kaynak paketi: oyunun bozulduğu şeyi değiştiriyor ve o sırada açıktı

pages-crash-pack-off-tip = Paketi oyun ayarlarında kapatırım. Tek düğmeyle geri açılır.

pages-crash-calm = Bundan sonra { $n } kez daha oynadın ve çökme tekrarlanmadı.

pages-crash-after = Çökmeler { $ago } yapılan değişikliklerden sonra başladı: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}ve { $rest } tane daha
    }. Onlardan önce her şey çalışıyorduysa eski haline döndür.

pages-crash-undo = Eski haline döndür

pages-crash-changed-since = Bu çökmeden sonra modları değiştirdin ({ $ago }). Oyuna gir ve tekrarlanıp tekrarlanmadığına bak.

pages-crash-later = Bundan sonra oyun açıldı ama henüz bir dünyaya girip sakince çıktığın bir oyun olmadı. Olunca çökme eskilere geçer.

pages-crash-came-back = Bu çökme daha önce kaybolmuş, sonra geri gelmişti.

pages-crash-details = Ayrıntılar
pages-crash-hide = Ana sayfadan gizle
pages-crash-show = Ana sayfada göster
pages-crash-started = Oyun daha sonra başarıyla başladı.

pages-crash-shaders = Çökmeler sırasında shader'lar: { $list }

pages-crash-shaders-off = kapalıydı

pages-crash-memory = Oyunun belleği (en fazla): { $memory }

pages-crash-mib = MB

pages-crash-times = Ne zaman: { $list }

pages-changed-none = Son çökmesiz oyundan ({ $calm }) beri modlar ve kaynak paketleri değişmedi.

pages-changed-head = Son çökmesiz oyundan ({ $calm }) beri değişenler

pages-changed-pack-on = “{ $name }” kaynak paketi açıldı

pages-changed-pack-off = “{ $name }” kaynak paketi kapatıldı

pages-changed-added-mod = Mod eklendi: “{ $name }” { $version }

pages-changed-added-library = Kütüphane eklendi: “{ $name }” { $version }

pages-changed-removed-mod = Mod kaldırıldı: “{ $name }”

pages-changed-removed-library = Kütüphane kaldırıldı: “{ $name }”

pages-changed-version = “{ $name }”: eski sürüm { $then }, yeni sürüm { $now }

pages-changed-suspect = o da çökmeye karışmış

pages-changed-versions-tip = Önceki { $version } sürümünü geri getirebilirsin

pages-changed-more = ve { $n } değişiklik daha

pages-tip-memory = { $gb } GB ver

pages-tip-memory-tip = Başlatıcıdaki yüklemenin belleğini değiştiririm. “{ history-title }”nden geri alabilirsin.

pages-tip-copy-path = Yolu kopyala

pages-tip-copied = Kopyalandı

pages-tip-graphics = Grafik ayarları

pages-tip-graphics-tip = Windows grafik ayarları açılır

pages-tip-versions-tip = Bu modun başka bir sürümünü kur

pages-tip-cleanup-tip = Neyin ne kadar yer kapladığını gör ve eskileri sil

pages-why-named = mod yükleyicisi onu söyledi

pages-why-owner = { $kind ->
        [block] bu onun bloğu
        [mob] bu onun canlısı
        [item] bu onun eşyası
        [picture] bu onun resmi
       *[other] bu onun bir şeyi
    }

pages-why-code = hata olduğu anda kodu çalışıyordu

pages-why-mixin = oyunun bozulduğu yere kendi kodunu ekledi

pages-why-engine = hemen her hata içinden geçer — kendisi nadiren suçludur

pages-why-gone = şu an kurulu değil

pages-why-updated = o zamandan beri güncellendi: önceki { $then }, şimdiki { $now }

pages-authors-looking = Modun yapımcıları bu hatayı biliyor mu diye bakıyorum…

pages-authors-search = Modun yapımcılarında ara

pages-authors-search-tip = Modun GitHub sayfasında benzer hata bildirimlerini ararım

pages-authors-error = Olmadı: yapımcılarda arama yapılamadı: { $error }

pages-authors-none = Modun yapımcılarında benzer bir bildirim bulunamadı.

pages-authors-open = Modun hata sayfasını aç

pages-authors-open-tip = Çökmeyi orada yapımcılara anlatabilirsin

pages-authors-known = Modun yapımcıları bu hatayı biliyor

pages-authors-alike = Modun yapımcılarında benzer bir şey var — belki odur

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] henüz düzeltilmedi
        [fixed] düzeltildi olarak işaretlendi: modun yeni sürümü yardımcı olur
       *[closed] düzeltilmeden kapatıldı
    } · güncelleme: { $when }

pages-settings-mod-tip = Bu modun ayarları — modun kendisindekilerin aynısı

pages-settings-shader-tip = Bu shader'ın ayarları — Iris'tekilerin aynısı

pages-one-shader = Bir shader seç. Aynı anda yalnızca biri çalışabilir.

pages-fix-wait = Düzeltmeler zaten sırada veya mod sürümleri sabitlenmiş.
