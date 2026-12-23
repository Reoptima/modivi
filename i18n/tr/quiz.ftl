# src/launcher/quiz.rs ve quiz_view.rs metinleri. Notlar Rusça dosyada.

quiz-title = Mod seçimi
quiz-about = Birkaç soru, ve Modivi senin oynama şekline uyan modları seçer. Yalnızca henüz olmayanları kurar.
quiz-step = Adım { $n }/2: { $name }
quiz-step-loader = Yükleyici
quiz-step-wishes = Oyunda ne istiyorsun
quiz-next = İleri

quiz-loader-question = Hangi mod yükleyicisi kurulsun?
quiz-loader-about = Yükleyici modları çalıştırır. Her mod kendi yükleyicisi için yapılır, bu yüzden hangi modları kurabileceğin bu seçime bağlıdır.
quiz-mod-first = “{ $name }” için bir mod yükleyici gerekiyor, bu oyunda ise henüz yok. Yükleyiciyi burada kur, sonra mod için “{ main-nav-catalog }” sayfasına dön.
quiz-recommended = Önerilen
quiz-count = Modrinth'te Minecraft { $mc } için mod sayısı: { $count }.
quiz-count-most = Modrinth'te Minecraft { $mc } için en çok mod: { $count }.
quiz-site = { $site } sitesi
quiz-fabric-first = Oyunun yeni sürümleri için genelde ilk o çıkar: sürümün çıktığı gün ya da daha önce.
quiz-fabric-modivi = Modivi onu Fabric API ile birlikte kendisi kurar ve aynı şekilde kaldırır: “{ history-title }” içinde tek bir kayıt olarak.
quiz-fabric-guide = Nasıl kurulur ve modlar nerede bulunur
quiz-neoforge-old = NeoForge için en çok mod Minecraft 1.21.1'de: { $count }.
quiz-neoforge-big = Teknoloji ve büyüyle ilgili birçok büyük mod onun ve Forge için yapılmıştır: Create, Mekanism, Applied Energistics 2. Oyunun yeni sürümleri için genelde daha geç çıkarlar.
quiz-neoforge-how = NeoForge sitesindeki kendi yükleyicisiyle kurulur. Kurulunca Modivi onu fark eder ve bu sorulara döner.
quiz-quilt = Fabric'ten ayrılan bir yükleyici: Fabric modlarının çoğunu çalıştırır, modlar Fabric API'yi ondan alır. Yükleyici 2022'den beri beta sürümünde; Quilt kendi kütüphanesi QSL'yi Aralık 2025'te kapattı. Modivi onu kendisi kurar.
quiz-forge = NeoForge'un 2023'te ayrıldığı yükleyici. Daha çok eski mod paketleri için gerekir. Sitesindeki kendi yükleyicisiyle kurulur.
quiz-forge-old = Forge için en çok mod Minecraft 1.20.1'de: { $count }.
quiz-more-loaders = İki yükleyici daha: Quilt ve Forge
quiz-no-numbers = Her birinde kaç mod olduğu şu an öğrenilemiyor: Modrinth yanıt vermedi.
quiz-loader-bar = Yükleyici: { $loader }

quiz-with = Başkalarıyla oynayacak mısın?
    .hint = Yalnızca Tek Oyunculu oynuyorsan hiçbir şey işaretleme.
quiz-host = Arkadaşlar için dünyam
    .text = Oyunda bu “Yerel Ağda Paylaş” düğmesi: arkadaşların yakındaki Wi-Fi'den ya da internetten girer.
quiz-server = Bir sunucuda
    .text = “Çok Oyunculu”daki bir sunucu. Bazı modlar orada yalnızca sunucuda da kuruluysa çalışır.
quiz-what = Ne eklensin?
    .hint = Birkaç tane seçebilirsin.
quiz-faster = Daha hızlı
    .text = Daha çok kare, daha akıcı bir oyun.
quiz-prettier = Daha güzel
    .text = Shader'lar: ışık, gölge, su ve gökyüzü.
quiz-handier = Daha kullanışlı
    .text = Harita, tarifler, ipuçları, envanter.
quiz-new = Oyunda yeni şeyler
    .text = Yaratıklar, bloklar, maceralar. Dünyaların bu modlara bağlı hâle gelir.

quiz-list = Kuracaklarım
quiz-group = { $wish }: { $all } içinden { $n } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $all } içinden { $n }
quiz-group-none = { $wish }: kurulacak bir şey yok
quiz-looking = Minecraft { $mc } için neler çıktığına bakıyorum…
quiz-looking-new = Hangi oyun sürümünün uyduğuna ve onun için neler çıktığına bakıyorum…
quiz-other-game = Minecraft { $shown } için Fabric API ile birlikte { $loader } yok, bu yüzden onu Minecraft { $mc } için kuracağım.
quiz-failed = Modrinth'e sorulamadı: { $error }
quiz-is-off = Zaten var ama kapalı: açacağım
quiz-taken = Zaten var: { $name }
quiz-refused = “{ $name }” ile uyuşmuyor
quiz-not-out = { $mc } için henüz yok
quiz-unasked = Modrinth'ten öğrenilemedi
quiz-needs-shaders = Iris gerekli: o olmadan shader görünmez
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = “{ $name }” nedir: açıklama ve resimler
quiz-none-out = Bu setin modları { $loader } { $mc } için henüz çıkmadı.
quiz-speed-page = Başka neler yapabilirsin: “{ speed-title }”
quiz-already = Zaten var: { $names }
quiz-who-host = yalnızca sende
    .tip = Arkadaşlarının kurması gerekmez: bu mod olmadan girerler.
quiz-who-all = herkeste gerekli
    .tip = Yalnızca birlikte oynayan herkeste ve sunucuda kuruluyken çalışır.
quiz-server-about = Hız, harita ve tarif modlarına her sunucu izin verir. Yeni blok ekleyen modlar sunucudakilerle aynı olmalı; bunu sunucu kontrolü gösterir.
quiz-new-about = Böyle binlerce mod var, onları kendin seçmen daha iyi. “{ main-nav-catalog }” içinde “{ ui-category-adventure }”, “{ ui-category-mobs }”, “{ ui-category-worldgen }” ve “{ ui-category-decoration }” bölümleri var.
quiz-new-find = “{ main-nav-catalog }” aç
quiz-api = Ve Fabric API: Fabric modlarının neredeyse hepsinin ihtiyaç duyduğu temel.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Temel
quiz-api-row = Fabric modlarının neredeyse hepsi buna ihtiyaç duyar: o olmadan çoğu açılmaz.
quiz-nothing-asked = Oyunda ne istediğini işaretle.

quiz-mod-iris = Shader'ları gösterir ve Sodium ile birlikte çalışır.
quiz-mod-oculus = Forge'lu bir oyunda shader'ları gösterir.
quiz-mod-complementary = Bir shader: yumuşak ışık, gölgeler, su ve bulutlar. Hemen açılır; “{ pages-tab-shaders }” listesinden kapatabilirsin.
quiz-mod-lights = Elindeki meşale de etrafı aydınlatır, yalnızca yere konan değil.
quiz-mod-minimap = Ekranın köşesinde küçük bir harita.
quiz-mod-worldmap = Şimdiye kadar keşfettiğin her yerin büyük haritası.
quiz-mod-jei = Bütün eşyaların tarifleri: neyin neyden yapıldığı.
quiz-mod-jade = Ekranın üstünde bir ipucu: önündeki blok ya da yaratık ne.
quiz-mod-appleskin = Yiyeceğin ne kadar doyurduğunu gösterir.
quiz-mod-mousetweaks = Envanterdeki eşyaları fare ve tekerlekle daha hızlı taşı.
quiz-mod-zoomify = Dürbün gibi yakınlaştırma, tek tuşla.
quiz-mod-e4mc = Dünyana, arkadaşlarının internetten gireceği bir adres verir; modem ayarı gerekmez. Bağlantı, modun yapımcısının sunucularından geçer.
quiz-mod-voice = Dünyanda oynayanlarla sesli konuşma. Yakındaki Wi-Fi'den yerel ağda paylaşılan dünyada çalışır; ses e4mc üzerinden geçmez. Kendiliğinden işaretli değil: sesli konuşmak istiyorsan işaretle.
quiz-server-jei = Sunucuda tarifler yalnızca JEI orada da kuruluysa görünür.
quiz-server-minimap = Bazı sunucular haritada diğer oyuncuları ve yaratıkları göstermeye izin vermez.

quiz-bar-first = Önce { $loader } kur
quiz-by-hand = Yükleyiciyi { $loader } sitesinden indir, aç, { common-install-client } seç ve onayla. Yükleyici bir .jar dosyasıdır; açılmazsa bilgisayarda Java yok demektir, o zaman Fabric'i seçmek daha kolay. Yükleyici kurulunca Modivi onu fark eder ve bu listeyi açar.
quiz-pick-fabric = Fabric'i seç

quiz-bar = { $loader } ve Minecraft { $mc } için { $n } mod
quiz-install = { $n } modu kur
    .tip = Hepsi “{ history-title }” içinde tek bir kayıt olarak girer ve aynı şekilde geri alınır.
quiz-bar-none = İşaretlediklerinin hepsi zaten var
quiz-see-list = Listeyi gör

quiz-after = Kurduktan sonra
    .catalog = Daha çok mod bul
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Bu setlerin modları yeni blok ya da eşya eklemez; bu yüzden dünyaların onlara bağlı olmaz: istediğini sonra kapatabilirsin. Bir şey hoşuna gitmezse her şey “{ history-title }” içinden geri gelir.
quiz-ask-check = Bu modlar kurulursa oyun açılmayabilir

quiz-other-no-loader = Bu oyun örneğinde mod yükleyicisi yok. Onu { $launcher } kurar: bu örneğin ayarlarında ya da Fabric'li yeni bir örnekte. Yükleyici orada olunca buraya dön; Modivi modları seçer.
quiz-has-loader = Yükleyici: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = Yükleyiciyi { $launcher } değiştirir, örneğin ayarlarında.

quiz-offer = Daha çok mod seçilsin mi?
    .text = Birkaç soru, ve Modivi hız, görünüm, kolaylık ve arkadaşlarla oynamak için modlar önerir. Yalnızca henüz olmayanları kurar.
    .later = Şimdi değil
    .never = Bir daha sorma

quiz-ask-new = Modlarla oynamaya başlansın mı?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = { $n } mod kurulsun mu?
quiz-ok = Kur
quiz-ask-what = Modivi, Minecraft { $mc } için { $loader } { $version } kuracak ve başlatıcıya “{ $name }” yüklemesini ekleyecek. Başlatıcı onu kendisi seçecek.
quiz-ask-download = Oyunun kendisini ({ $mc }) başlatıcı, sen orada “{ starter-play }” düğmesine basınca indirir; bu yüzden ilk açılış her zamankinden uzun sürer.
quiz-ask-close = Bundan önce Minecraft başlatıcısını kapat: açık bir başlatıcı yeni yüklemeyi görmez.
quiz-ask-open = Minecraft başlatıcısı şu an açık. Kapat, sonra “{ quiz-ok }” düğmesine bas.
quiz-mod-menu = Oyunun menüsünde tüm modları ve ayarlarını gösteren bir “Modlar” düğmesi.
