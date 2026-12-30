# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Ara
    .tip = Her şeyi bul: bir sayfa, bir mod ya da onun bir ayarı ({ $keys })
search-hint = Ne arıyorsun? Bir sayfa, bir mod ya da bir ayar
search-start = Örneğin: “kasıyor”, “Sodium”, “sis” ya da “geri al”.
search-nothing = Hiçbir şey bulunamadı. Başka bir kelime dene — ya da Modrinth'te ara.
search-reading = Modların ayarlarını okuyorum…
search-layout = Galiba başka bir klavye düzeni açıktı. “{ $query }” arıyorum.
search-group-places = Sayfalar ve işlemler
search-group-items = Kurulu
search-more = { $n } tane daha — göster
search-modrinth = Modrinth'te “{ $query }” ara
    .sub = Oyunun için yeni modlar
search-keys-pick = seç
search-keys-open = aç
search-keys-close = kapat
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Kaynak paketi
    [shader] Shader
    [datapack] Veri paketi
    [plugin] Eklenti
    [library] Kütüphane
   *[mod] Mod
}
search-off = kapalı
search-on-value = açık
search-off-value = kapalı

## Where each place is in the window: under its name

search-spot-menu = Menü
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Oyunum: oynanabilir mi
    .words = ana sayfa başlangıç kontrol sorunlar hatalar hepsini düzelt hazır dünyalar oynayabilir miyim
search-go-mods = Modlarım
    .words = mod paketi liste kurulu aç kapat kaldır sil kütüphaneler yardımcılar
search-go-updates = Güncellemeler
    .words = hepsini güncelle yeni sürümler eski { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Kapalı modlar
    .words = devre dışı kapattım çalışmıyor
search-go-packs = { pages-tab-packs }
    .words = dokular doku paketleri resource pack resimler sesler
search-go-shaders = { pages-tab-shaders }
    .words = gölgeler ışık grafik güzel Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapack dünyalar
search-go-catalog = { main-nav-catalog }
    .words = yeni modlar katalog indir kur ekle Modrinth kaynak paketleri shader
search-go-crashes = { main-nav-crashes }
    .words = çöküyor crash kapanıyor açılmıyor başlamıyor hata bozuldu
search-go-more = { main-nav-more }
    .words = diğer geri kalan menü
search-go-upgrade = { pages-tab-upgrade }
    .words = oyunu güncelle sürüm değiştir Minecraft
search-go-speed = { speed-title }
    .words = lag yavaş takılıyor kasıyor fps hızlandır performans optimizasyon görüş mesafesi Sodium Lithium bellek RAM
search-go-keys = { keys-title }
    .words = kontroller kısayollar düğmeler çakışma aynı tuş iki işlem yeniden ata
search-go-server = { more-server }
    .words = sunucu çok oyunculu katıl bağlan girebilir miyim sunucu modları
search-go-own-server = { own_server-title }
    .words = kendi sunucum benim sunucum sunucu klasörü server.properties eula sunucu modları eşitle eşitleme Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = ver gönder kaydet dosya mrpack resim Wi-Fi dışa aktar mod listesi
search-go-take = Başkasının mod paketini al
    .words = al kabul et içe aktar aç dosya mrpack resim Wi-Fi arkadaş
search-go-world = { world_share-title }
    .words = dünya paylaş dünya gönder dünya kaydet harita arkadaş
search-go-history = { history-title }
    .words = geçmiş geri al eski haline getir geri dön yedek ne değişti
search-go-cleaning = { space-title }
    .words = disk alanı yer aç temizle eskileri sil yedekler kayıtlar raporlar önbellek
search-go-access = { access-title }
    .words = erişilebilirlik büyük metin yazı küçük zor görünüyor karşıtlık kontrast yüksek karşıtlık ekran okuyucusu NVDA animasyon hareket bildirimler mesajlar
search-go-settings = Modivi ayarları
    .words = seçenekler program beta sürümler
search-go-memory = { setup-memory-title }
    .words = RAM bellek gigabayt bellek yetmiyor ayır
search-go-language = Pencere dili
    .words = dil çeviri Türkçe İngilizce
search-go-update = Modivi sürümü ve güncellemeleri
    .words = Modivi'yi güncelle güncellemeleri kontrol et sürüm sürüm numarası hangi sürüm beta yeni
search-go-playful = { setup-playful }
    .words = animasyonlar animasyon hareket eğlenceli canlı yaylanan kıvılcım onay animasyonları kapat
search-go-festive = { setup-festive }
    .words = kış kar yılbaşı yeni yıl bayram karı kaldır kapat
search-go-card = { setup-card-title }
    .words = ekran kartı grafik gpu nvidia geforce rtx intel amd radeon 3d akıcı pil
search-go-parts = { setup-parts }
    .words = indirme indir yavaş donuyor takıldı kesiliyor inmiyor parça
search-go-folder = { more-folder }
    .words = klasörü aç .minecraft gezgin dosyalar
search-go-tune = { settings-all-title }
    .words = config yapılandırma mod seçenekleri shader ayarları
search-go-tour = { setup-tour-title }
    .words = yardım nasıl kullanılır ipuçları rehber nerede
search-go-play = Oyna
    .words = oyunu başlat aç başlatıcı launcher başla
search-go-check = Tekrar kontrol et
    .words = yeniden kontrol yenile modları kontrol et
search-go-quiz = { quiz-title }
    .words = anket seçim ne kurulsun modlarla oynamaya başla başlangıç seti Fabric NeoForge yükleyici arkadaşlar için modlar shader harita
search-go-tips = { tour-tips }
    .words = ipuçları ipucu yardım tur eğitim gruplar daha fazla dünya harita
search-go-news = { tour-news }
    .words = yenilikler neler yeni yazı özellikler resimler sürüm hakkında
search-go-support = { support-title }
    .words = destek yardım yıldız github bağlantı anlat bağış donate ko-fi kofi patreon fikir öner geri bildirim
search-go-game = Oyun seç
    .words = oyun sürümü yükleme başlatıcı launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = yapay zeka AI claude chatgpt codex mcp bağla
search-go-wait = { setup-wait-title }
    .words = bekle bekleme saniye zamanlayıcı geri sayım sil hemen düğme bekleme

search-at-tip = Yalnızca bir modda aramak için @ ve modun adını yaz.
search-no-mod = “{ $name }” adında kurulu bir mod yok.
search-mod-nothing = Bu modda bir şey bulunamadı. Başka bir kelime dene.
