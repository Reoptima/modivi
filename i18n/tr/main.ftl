main-logo-tip = Modivi — Latince modus vivendi'den, yani “birlikte yaşama yolu”: modlar birbiriyle iyi geçinsin diye

main-help-tip = Programı nasıl kullanacağın: kısa bir tur

main-lang-tip = Pencere dili

main-tagline = Minecraft mod ve dünyalarında düzen

main-game = Oyun
    .none = Bulunamadı
    .tip = Modivi'nin modlarını denetlediği yükleme. Genelde en son oynadığın.
    .tip-others = Hangi yükleme denetlensin: Minecraft başlatıcısından mı, başka bir başlatıcıdan mı.

main-game-instance = { $name } ({ $launcher })

main-play = Oyna
    .open = Oyun açık

main-play-running = Oyun zaten açık

main-play-lost = { $launcher ->
        [prism] Prism Launcher'ı
        [modrinth] Modrinth App'i
        [curseforge] CurseForge App'i
        [atlauncher] ATLauncher'ı
       *[official] Minecraft başlatıcısını
    } açarım. Ama şimdilik buralara girme: { $place }. Orada “{ $name }” modu ile oynandı, şimdi ise yok — ondan gelen her şey kaybolur. Nasıl düzeltileceği “Oyunum” sayfasında.

main-play-errors = { $launcher ->
        [prism] Prism Launcher'ı
        [modrinth] Modrinth App'i
        [curseforge] CurseForge App'i
        [atlauncher] ATLauncher'ı
       *[official] Minecraft başlatıcısını
    } açarım. Ama önce “Oyunum” sayfasındaki { $n } hatayı düzelt — yoksa oyun açılmayabilir.

main-play-ready = { $launcher ->
        [prism] Prism Launcher'ı açarım — orada “{ $game }” oyun örneğini başlat
        [modrinth] Modrinth App'i açarım — orada “{ $game }” oyun örneğini başlat
        [curseforge] CurseForge App'i açarım — orada “{ $game }” oyun örneğini başlat
        [atlauncher] ATLauncher'ı açarım — orada “{ $game }” oyun örneğini başlat
       *[official] Minecraft başlatıcısını açarım — orada “Oyna”ya bas
    }

main-launcher-opening = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft başlatıcısı
    } açılıyor…

main-launcher-failed = Olmadı: { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft başlatıcısı
    } açılamadı
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft başlatıcısı
    } bu bilgisayarda bulunamadı. Kendin aç.

main-refresh = Tekrar kontrol et
    .tip = Dosyalara ve güncellemelere yeniden bak

main-checked = { $n ->
        [0] Şimdilik kontrol edilecek bir şey yok
       *[other] { $n } dosya kontrol edildi, { $whole },{ $tenths } sn sürdü
    }

main-offline = Modrinth'e bağlanılamadı — güncellemeler kontrol edilmedi
main-offline-down = Modrinth şu an çalışmıyor — güncellemeler kontrol edilmedi
main-offline-closed = Modrinth bu ağdan bağlanmaya izin vermiyor — güncellemeler kontrol edilmedi
main-offline-busy = Modrinth bir dakika beklemeni istiyor — güncellemeler kontrol edilmedi
main-offline-old = Modrinth artık Modivi'nin bu sürümüne yanıt vermiyor — Modivi'yi güncelle
main-offline-clock = Bilgisayarın saati yanlış görünüyor — güncellemeler kontrol edilmedi
main-offline-swapped = Bir şey Modrinth bağlantısının arasına giriyor (antivirüs, okul veya iş ağı) — güncellemeler kontrol edilmedi
main-offline-remembered = Modlar, Modrinth'e en son bakıldığı andaki ({ $ago }) haliyle gösteriliyor.

main-nav-home = Oyunum

main-nav-build = Modlarım

main-nav-more = Daha fazla

main-nav-crashes = Çökmeler

main-nav-catalog = Yenilerini bul

main-running = Oyun şu anda açık
    .text = Kurabilir ve güncelleyebilirsin: oyunu kapattığında hepsi yerine geçer.

main-loading = Nelerin kurulu olduğuna bakıyorum…

main-loader = { $loader } { $version } sürümüne güncellensin mi?
    .ok = Güncelle
    .note = { $name } kurulum programının yaptığını yaparım: yeni sürümü eklerim ve başlatıcıdaki yüklemeni ona geçiririm. Modların yerinde kalır.
    .note-own = Bu sürümün dosyasında sadece { $name } parçalarını değiştiririm, gerisi olduğu gibi kalır. Bu sürümü başlatan bütün yüklemeler yeni yükleyiciyi alır. Modların yerinde kalır.

main-memory = Oyuna { $gb } GB bellek verilsin mi?
    .ok = Ver
    .note = Minecraft başlatıcısındaki yüklemende sadece belleği değiştiririm (“[JVM bağımsız değişkenleri](term-jvm-args)” içinde -Xmx'ten sonraki sayı). Gerisi olduğu gibi kalır.

main-close-launcher = Bundan önce Minecraft başlatıcısını kapat, yoksa kendi ayarlarının üstüne yazabilir. Her şeyi “{ history-title }”nden geri alabilirsin.

main-update-files = { $kind ->
        [mods] { $n } mod güncellensin mi?
        [packs] { $n } kaynak paketi güncellensin mi?
        [shaders] { $n } shader güncellensin mi?
        [datapacks] { $n } veri paketi güncellensin mi?
       *[files] { $n } dosya güncellensin mi?
    }
    .ok = Güncelle
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Modivi değiştirmeden önce indirilen dosyayı ve etkin modları kontrol eder. Yeni bir çakışma olursa veya kontrol tamamlanamazsa mod olduğu gibi kalır.
main-back-files = { $n ->
        [1] Eski sürüme dönülsün mü?
       *[other] { $n } dosya eski sürümüne dönsün mü?
    }
    .ok = Geri dön

main-remove-files = { $n } dosya kaldırılsın mı?
    .ok = Kaldır

main-remove-some = Seçilenler kaldırılsın mı? ({ $n })

main-off-files = { $n } dosya kapatılsın mı?
    .ok = Yine de kapat

main-needed-by = “{ $name }” modunu şunlar kullanıyor: { $users }. O olmadan çalışmayı bırakırlar.

main-worlds-risk = “{ $name }” modu ile şurada oynandı: { $place }. Mod olmadan oraya girersen, ondan gelen her şey (yapılar, eşyalar, canlılar) sonsuza dek kaybolur. Girmediğin sürece hiçbir şey kaybolmaz: modu geri getirebilirsin.

main-update-line = { $name }: { $from } yerine { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = { $n } değişiklik yapılsın mı?
    .ok = Değiştir
main-group-off = Modivi'nin kendi çözemedikleri — kapatabilirsin
main-changes-left = Düğmesi olmayan { $n } sorun daha var: ne yapılacağı “{ main-nav-home }” sayfasında sorunun kendisinde yazıyor.
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Kaldır: “{ $name }” ({ $file })
main-change-off = Kapat: “{ $name }”
main-change-on = Aç: “{ $name }”
# $to: the new version (may end with a mark like " (beta)").
main-change-update = “{ $name }”, { $to } sürümüne güncelle
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = { $file } ayar dosyasını değiştir
main-change-other = Başka bir düzeltme

main-switch-stopped = Modlara dokunmadım: başlatıcı eski oyun sürümünde kaldı

main-failed-error = Olmadı: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = modlar { $mods }, kütüphaneler { $libraries }, kaynak paketleri { $packs }, shader'lar { $shaders }, veri paketleri { $datapacks }, Modrinth'te { $known }

main-check-offline = Modrinth'e ulaşılamıyor: { $error }

main-check-error = HATA

main-check-warning = DİKKAT

main-check-info = BİLGİ

main-check-update = GÜNCELLE

main-check-crash = ÇÖKME

main-check-page = Mod sayfası: { $url }
main-check-site = { $loader } sitesi: { $url }

main-check-not-in-all = “Hepsini güncelle”ye dahil değil

main-check-came-back = daha önce kaybolmuş ve geri gelmiş

main-check-quiet = tekrarlanmadı: sonrasında { $n } sorunsuz oyun

main-check-suspects = şüpheliler: { $names }

main-check-changed = değişenler (son oyun: { $game }): { $list }

main-check-unchanged = değişenler (son oyun: { $game }): hiçbiri

main-check-button = düğme

main-task-install = { $name } kur
main-task-installs = { $n } mod kur
main-task-updates = { $n } modu güncelle
main-task-undo = Eski haline döndür
main-task-changes = { $n } değişiklik
main-why-version = Bu, oyunun { $was } sürümü içindi ama şimdi { $now } kurulu. Mod listesine bak: yeni sürümün güncellemeleri orada olacak.

main-play-after = Önce sıradakileri kuracağım, sonra başlatıcıyı kendim açacağım.
main-play-after-set = Her şey kurulunca oyun kendiliğinden açılacak. Bir daha tıklarsan açmam.
main-game-named = Yükleme: { $game }
main-why-needed = “{ $name }” artık şunlar için gerekli: { $users }. Yine de kaldırmak istersen mod listesinde “Kaldır”a bir daha bas.

main-task-new-install = “{ $name }” yüklemesini oluştur

main-why-copies-before = Bundan önce dünya kopyalanamadı, bu yüzden sonrasında hiçbir şeyi değiştirmedim.
main-why-undo-before = Bundan önceki değişiklik sonuna kadar geri alınamadı, bu yüzden kalanlara dokunmuyorum: yoksa dosyalar karışır. Geri alınmayan: { $n } değişiklik. Onları “{ history-title }” içinden yeniden geri alabilirsin.

main-task-key = Tuş atamasını değiştir

main-task-distance = Görüş ve simülasyon mesafesini değiştir

main-task-move = Minecraft { $mc } sürümüne geçiş
main-task-copy-world = “{ $name }” dünyasının kopyası
main-task-world-back = Kopyadan “{ $name }” dünyası
main-worlds-stopped = Dünyaları kopyalardan geri getirmedim: önce diğer her şey geri dönmeli
