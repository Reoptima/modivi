
upgrade-loading = Hangi oyun sürümlerinin çıktığına bakıyorum…

upgrade-error = Olmadı: sürüm listesi öğrenilemedi: { $error }


upgrade-newest = Zaten oyunun en yeni sürümündesin ({ $version }) — bakılacak bir şey yok.

upgrade-target = Yeni sürüm:

upgrade-check = Kontrol et

upgrade-snapshots = Deneme sürümlerini göster

upgrade-snapshots-tip = Snapshot'lar ve ön sürümler: gerçek sürümden önce çıkarlar

upgrade-ok = { $version } sürümüne geçebilirsin

upgrade-ok-text = { $out } modun yeni sürüm için hazır sürümleri var{ $likely ->
        [0] {""}
       *[other] , kalan { $likely } tanesi büyük ihtimalle böyle de açılır
    }.

# In place of it when there are no mods.
upgrade-ok-none = Bu oyunda mod yok, kontrol edilecek bir şey de yok.
upgrade-wait = Minecraft { $version } için bütün modlar hazır değil

upgrade-wait-text = Çıkanlar: { $out } / { $all }{ $likely ->
        [0] {""}
       *[other] , { $likely } tanesi daha büyük ihtimalle böyle de açılır
    }. { $wait } mod şimdilik açılmaz: bekleyebilirsin — ya da onlarsız geçersin, ben onları kapatırım.

upgrade-go-title = { $version } sürümüne geç

upgrade-go-about = Çıkanları güncellerim, orada açılmayanları kapatırım ve başlatıcıyı yeni sürüme geçiririm. Önce gösterip soracağım; tek düğmeyle geri alınır.

upgrade-go-no-loader = { $version } için { $loader } henüz çıkmadı — şimdilik geçilemez.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Modivi tek düğmeyle sadece Fabric veya Quilt olan oyunları geçirebilir, bu oyunda ise mod yükleyici yok. Başlatıcıda { $version } sürümünü seçmen yeterli.
upgrade-go-only-fabric-quilt = Tek düğmeyle sadece Fabric ve Quilt'ten geçebilirim.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Bu oyun sürümü elle ayarlanmış gibi görünüyor. Onu kendim değiştirmem: içine eklenenler kaybolurdu. { $loader } kurulum programı başlatıcıda yanına yeni bir sürüm kurar, bu da yerinde kalır.
upgrade-go-theirs = Bu oyunun sürümünü { $launcher } değiştirir: oyun örneğinin ayarlarında. Yeni sürümün modlarını sonra buradan güncellersin. Yanına yenisi de orada kurulur.

upgrade-go-prism = Bu örneğin sürümünü { $launcher } kendisi değiştirir. Ama Modivi, { $version } ve modlarınla yenisini yanına kurabilir.
upgrade-go-beside = { beside-way }…
upgrade-go = { $version } sürümüne geç…

upgrade-bar-tip = Yeşiller çıktı, maviler büyük ihtimalle açılır, turuncular şimdilik açılmaz, griler bilinmiyor

upgrade-library = kütüphane
upgrade-held = gereken { $library } henüz çıkmadı

upgrade-version = sürüm { $version }

upgrade-packs = Kaynak paketleri: { $all } paketten { $ok } tanesi için yeni sürüm çıktı (paketler çoğu zaman güncellemeden de çalışır).

upgrade-shaders = Shader'lar: { $all } paketten { $ok } tanesi için yeni sürüm çıktı (paketler çoğu zaman güncellemeden de çalışır).

upgrade-ready-out = çıktı
    .sub = sürümleri var
    .about = Çıktı: yeni sürüm için kendi sürümleri var

upgrade-ready-likely = büyük ihtimalle
    .sub = böyle de açılır
    .about = Büyük ihtimalle açılır: yapımcı yeni sürümleri yasaklamamış ama emin değilim

upgrade-ready-not-yet = henüz değil
    .sub = şimdilik açılmaz
    .about = Henüz çıkmadı: yeni sürümleri çıkana kadar açılmaz

upgrade-ready-unknown = bilinmiyor
    .sub = Modrinth'te yok
    .about = Bilinmiyor: Modrinth'te yoklar — yapımcının sitesinden kontrol et

upgrade-switch = Minecraft { $mc } sürümüne geçilsin mi?
    .ok = { $mc } sürümüne geç

upgrade-switch-test = Bu oyunun deneme sürümü: hataları olabilir, modları da nadir çıkar.

upgrade-switch-worlds = Şu dünyalarda { $mc } için henüz çıkmamış modlardan eşyalar var: { $place }. Yeni sürümde buralara girme, o modlar çıkana kadar — yoksa eşyaları sonsuza dek kaybolur.

upgrade-switch-up = Güncellenecek
    .card = güncellenecek
    .short = bu sürüme uygun halleri var
    .about = { $mc } için yapılmış sürümleri Modrinth'ten indiririm. Eski dosyalar yedeğe gider.

upgrade-switch-keep = Kalacak
    .card = kalacak
    .short = büyük ihtimalle açılır
    .about = Bu modlara dokunmuyorum — her birinin yanında nedeni yazıyor. Büyük ihtimalle böyle de açılırlar ama emin değilim.

upgrade-switch-off = Kapatılacak
    .card = kapatılacak
    .short = şimdilik açılmaz
    .about = Yeni sürümleri henüz yok, eskileri de yeni oyunda açılmaz. Dosyalar kalır: çıkınca sen açarsın. Kutucuğu kaldırırsan mod açık kalır — oyun da büyük ihtimalle açılmaz.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — gereken { $library } henüz çıkmadı
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — yeni mod, o olmadan çalışmayan: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Tam kontrol edilmedi, dosyanın bir kısmı önceden okunamadı: { $names }

upgrade-step-worlds =
    Dünyaları
    kopyalarım
    .tip = Geçişten önce işaretli dünyaların kopyalarını yaparım. Biri bile olmazsa geçişe başlamam.
upgrade-step-loader =
    { $name } { $loader }
    { $mc } için
    .tip = Yeni sürüm için mod yükleyicisini kurarım ve başlatıcıdaki yüklemeni ona geçiririm. Bellek ve diğer ayarları kalır.

upgrade-step-mods =
    Modları güncelle
    ve kapat
    .tip = Yeni sürümleri sadece Modrinth'ten indirir ve kontrol ederim. Hiçbir şey silinmez: eski dosyalar yedeğe gider, kapatılanlar klasörde kalır.

upgrade-step-play =
    “Oyna” —
    başlatıcı oyunu indirir
    .tip = { $mc } oyununun kendisini “Oyna”ya basınca başlatıcı indirir. Birkaç dakika sürer.

upgrade-step-undo =
    Vazgeçersen —
    “{ windows-undo }”
    .tip = Her şey “{ history-title }”nde tek düğmeyle geri gelir. Yeni sürümde açtığın dünyalar, geçişten önce yapılan kopyalardan geri gelir.

upgrade-window-how = NASIL OLACAK

upgrade-window-mods = MODLARA NE OLACAK


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
