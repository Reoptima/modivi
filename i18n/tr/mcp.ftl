mcp-title = Yapay zekâ uygulamaları
mcp-about = Bu bilgisayardaki Claude, ChatGPT veya başka bir yapay zekâ, Modivi üzerinden modlarınla çalışabilecek. Modivi'nin kendi yapay zekâsı yok.
mcp-tools = Yapay zekânın Modivi'ye sormasına izin ver
    .hint = Modları, sorunları, çökmeleri, ayarları ve dünyaların adlarını görecek.
mcp-deeds = Oyunu değiştirebilir
    .hint = Mod kurar, günceller, kapatır ve ayarları değiştirir. Önce planı gösterir.
mcp-alone = “{ mcp-plan-yes }” düğmesi olmadan hemen yap
    .hint = Yapay zekâ kendisi karar verir. “{ history-title }” içinden geri alabilirsin.
mcp-private = Modivi'nin yanıtları, bağladığın yapay zekâya gider.
    .hint = Bilgisayardaki adını, takma adını, klasörleri, sunucu adreslerini ve sohbeti Modivi yanıtlardan çıkarır.
mcp-past = İşaretler, yapay zekânın Modivi üzerinden yaptıkları için geçerlidir.
    .hint = Bilgisayardaki dosyalara kendisi erişebiliyorsa oyunu Modivi olmadan da değiştirebilir. Modivi böyle değişiklikleri geri alamaz.
mcp-connect-open = Bağla…
mcp-history = Yapay zekânın değiştirdikleri
mcp-moved = Modivi artık başka bir yerde ve yapay zekâ onu bulamaz. Yeniden bağla.
mcp-connect = Yapay zekâ bağla
mcp-connect-needs = Bu bilgisayarda bir uygulama gerekir: tarayıcıdan veya telefondan olmaz.
mcp-connect-place = Yapay zekâ Modivi'yi şu anda bulunduğu yerden açacak, ama bu klasör bir gün temizlenebilir. Önce Modivi'yi kalıcı bir yere taşı.
mcp-connect-drag = Modivi şu anda geçici bir yerden açık, yapay zekâ onu sonra orada bulamaz. Modivi'yi “Uygulamalar” klasörüne sürükle ve oradan aç.
mcp-claude = Claude
mcp-claude-about = Claude, Modivi sayfasını açacak: orada “Install” düğmesine bas. Kırmızı uyarıyı dosyadan gelen her uzantıda gösterir.
mcp-claude-connect = Claude'a bağla
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT, Modivi sayfasını açacak: orada “Bağla” düğmesine bas. Codex de onunla birlikte bağlanır.
mcp-chatgpt-again = Modivi orada zaten varsa önce onu kaldır, sonra bağla: yoksa ChatGPT, Modivi'yi eski yerinden açmaya devam eder.
mcp-chatgpt-connect = ChatGPT'ye bağla
mcp-connect-shown = Modivi sayfası şurada açıldı: { $app }.
mcp-connect-none = Bu bilgisayarda { $app } uygulaması bulunamadı.
mcp-connect-failed = Modivi sayfası şurada açılamadı: { $app }.
mcp-other = Başka bir uygulama
mcp-other-about = MCP ile program bağlayabilen herhangi bir uygulama: LM Studio, Claude Code.
mcp-other-copy = Ayarı kopyala
mcp-other-copied = Kopyalandı. Uygulamanın ayarlarına yapıştır.
mcp-connect-then = Sonra yapay zekâya sıradan sözlerle yaz, örneğin: “Oyunun neden çöktüğüne Modivi ile bak ve düzelt”.
mcp-connect-age = Her yapay zekânın kendi yaş kuralları var
mcp-page = Minecraft: Java Edition oyunun: modlar, çökmeler ve ayarlar. Yalnızca Modivi'de izin verirsen bir şeyi değiştirir.
mcp-page-short = Minecraft: Java Edition modların, çökmelerin ve ayarların
mcp-alone-ask = Yapay zekâ kendisi karar versin mi?
mcp-alone-does = Sormadan, hemen mod kuracak, güncelleyecek, kapatacak ve ayarları değiştirecek. Modlar yalnızca Modrinth'ten gelir, eski dosyalar kopyalarda kalır.
mcp-alone-risk = Yapay zekâ yanılabilir veya bir başkasının yazdığı mod açıklamasına inanabilir. Hiçbir şeyi sonsuza dek silemez ve dünyaları değiştiremez; yeni ve az bilinen bir mod yine de senin tıklamanı bekler.
mcp-alone-yes = İzin ver
mcp-plan = Yapay zekâ { $n } değişiklik öneriyor
mcp-plan-reads = Yapay zekâ değişiklik öneriyor
mcp-plan-reading = Ne olacağına bakıyorum…
mcp-plan-back = Yapay zekâ eski haline döndürmek istiyor
mcp-plan-from = { $app } · { $ago } · oyun { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = Yapay zekâ
mcp-plan-words = Onun sözleri, Modivi bunları kontrol etmedi:
mcp-plan-changed = Bu arada oyunun dosyaları değişti, bu yüzden plan yeniden hesaplandı. Bir kez daha bak.
mcp-plan-yes = Uygula
mcp-plan-no = Reddet
mcp-do = { $act ->
        [update] Güncelle: { $name }
        [older] Önceki sürüme döndür: { $name }
        [add] Kur: { $name }
        [on] Aç: { $name }
        [off] Kapat: { $name }
        [remove] Kaldır: { $name }
       *[copy] “{ $name }” dünyasını kopyala
    }
mcp-do-settings = “{ $name }” modunun ayarı
mcp-do-options = Oyun ayarı
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · Modrinth'ten
mcp-how-worlds = Bu modun blokları veya eşyaları şurada var: { $place }; { $lost ->
        [off] mod olmadan kaybolurlar
       *[older] eski sürümle bir kısmı kaybolur
    }. { $copy ->
        [made] { $n ->
            [1] Önce Modivi bu dünyayı kopyalar.
           *[other] Önce Modivi bu dünyaları kopyalar.
        }
       *[there] { $n ->
            [1] Bu dünyanın kopyası zaten var.
           *[other] Bu dünyaların kopyaları zaten var.
        }
    }
mcp-wait-copy = “{ $world }” dünyası kopyalanamıyor: { $why }
mcp-wait-room = Dünya kopyaları için { $lack } yer eksik.
mcp-wait-unread = “{ $name }” { $version } dosyası okunamadı, bu yüzden diğer modlarla uyumlu olup olmadığı bilinmiyor.
mcp-wait-new = “{ $name }” yeni ve az bilinen bir mod: { $loads } indirme, { $days } gündür Modrinth'te.
mcp-task = Yapay zekânın planı: { $n } değişiklik
mcp-task-back = Yapay zekânın değiştirdiklerini geri al
mcp-failed = Yapay zekânın planı olmadı, hiçbir şey değişmedi
mcp-failed-back = Yapay zekânın değişiklikleri geri alınamadı
mcp-did = Yapay zekâ { $n } değişiklik yaptı
mcp-did-words = { $ago } · onun sözleri: “{ $why }”
mcp-did-copied = { $n ->
        [1] Kopyalanan dünya: { $names }
       *[other] Kopyalanan dünyalar: { $names }
    }
mcp-did-fine = Modivi ardından oyunu kontrol etti: sorun yok.
mcp-did-seen = Anladım
mcp-did-undo = Eski haline döndür
mcp-did-more = ve { $n } tane daha
