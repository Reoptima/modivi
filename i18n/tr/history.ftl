history-title = Modivi'nin değiştirdikleri
history-hint = Her değişiklik geri alınabilir: eski dosyalar kopyalarda bekler.
history-reading = Nelerin değiştiği okunuyor…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Burada henüz geri alınabilecek bir değişiklik yok.

history-total = Kopyalar { $size } yer kaplıyor

history-free = Yer aç…
    .tip = “Disk alanı” açılır: orada bir aydan eski tüm kopyaları tek seferde silebilirsin
history-folder = Kopyaların klasörünü aç


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = { $when } tarihli kayıtla ortak dosyalar var: diskte yalnızca bir kez yer kaplıyorlar

history-what-exactly = Ayrıntı: { $n } dosya
history-old = eski kayıt: kaldırılan dosyalar geri gelir, yeni sürümler kalır — fazlalığı sonra “Oyunum” sayfası söyler
history-ai = Bunu yapay zekâ yaptı
history-undo = Eski haline döndür

history-delete-tip = Kopyayı kalıcı olarak sil. Bu değişiklik artık geri alınamaz.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Kopyayı kalıcı olarak sil: { $what }


history-step-on = açıldı: { $file }
history-step-off = kapatıldı: { $file }
history-step-replaced = değiştirildi: { $file }

history-step-swapped = { $old }, yerine { $new } geldi
history-step-removed = kaldırıldı: { $file }
history-step-added = eklendi: { $file }



history-files = { $act ->
        [updated] Güncellendi
        [added] Kuruldu
        [removed] Kaldırıldı
        [off] Kapatıldı
        [on] Açıldı
       *[changed] Değiştirildi
    }: { $what }

history-trim = “{ $world }” dünyası budandı

history-settings = Mod ayarları değişti: { $n } dosya
history-options = Oyun ayarları değişti
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Değişti: { $what }
history-launcher = Başlatıcıdaki yükleme değişti

history-world = { $act ->
        [added] “{ $name }” dünyası eklendi
        [removed] “{ $name }” dünyası kaldırıldı
       *[changed] “{ $name }” dünyası kopyadan geri getirildi
    }

history-mixed = { $n } dosya değişti: { $parts }

history-undone = Eski haline döndürüldü: { $what }



history-what-files = { $kind ->
        [mod] { $n } mod
        [pack] { $n } kaynak paketi
        [shader] { $n } shader
        [plugin] { $n } eklenti
       *[datapack] { $n } veri paketi
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } mod
        [pack] { $n } kaynak paketi
        [shader] { $n } shader
        [plugin] { $n } eklenti
       *[datapack] { $n } veri paketi
    } — { $names }

history-what-file = “{ $name }” { $kind ->
        [mod] modu
        [pack] kaynak paketi
        [shader] shader'ı
        [plugin] eklentisi
       *[datapack] veri paketi
    }

history-what-settings = mod ayarları: { $n } dosya
history-what-options = oyun ayarları
history-what-launcher = başlatıcıdaki yükleme

history-what-world = “{ $name }” dünyası

history-what-mixed = { $n } dosya: { $parts }

history-part-mods = modlar
history-part-packs = kaynak paketleri
history-part-shaders = shader'lar
history-part-datapacks = veri paketleri
history-part-plugins = eklentiler
history-part-worlds = dünyalar
history-part-settings = mod ayarları
history-part-options = oyun ayarları
history-part-launcher = başlatıcı
history-part-other = diğer dosyalar



history-undo-what = { $what } — { $ago }
history-undo-note = Bu değişiklikten sonra gelen dosyalar silinmez: onlar da bir kopyaya gider ve bu da geri alınabilir.



history-delete-ask = Kopya kalıcı olarak silinsin mi? ({ $size })
    .text = Modlar, dünyalar ve ayarların kendisi değişmez. Ama bu değişiklik artık geri alınamaz.
history-delete-shared = Kopya kalıcı olarak silinsin mi? ({ $size } boşalır)
    .text = Dosyalarının bir kısmı { $when } tarihli kayıtta da var: orada kalırlar ve o kayıt yine geri alınabilir. Modlar, dünyalar ve ayarların kendisi değişmez. Ama bu değişiklik artık geri alınamaz.
history-delete-go = { common-delete-forever }

history-unfinished = bitmedi: Modivi değişikliklerin ortasında kapatıldı. “{ history-undo }” önceden kurulanları da kaldırır.

history-bulk-hint = — birkaçını işaretle, hepsini birden eski haline döndür ya da kopyalarını sil

history-bulk-undo = Eski haline döndür ({ $n })
    .tip = İşaretli değişiklikleri sırayla, en yeniden en eskiye eski haline döndür

history-bulk-delete = Kopyaları sil ({ $n })
    .tip = İşaretli değişikliklerin kopyalarını kalıcı olarak sil. Bu değişiklikler artık geri alınamaz.

history-undo-many = { $n } değişiklik eski haline döndürülsün mü?
    .note = Sırayla, en yeniden en eskiye geri alınacaklar. Biri sonuna kadar geri alınamazsa, dosyalar karışmasın diye diğerlerine dokunmam. Bu değişikliklerden sonra gelen dosyalar silinmez: onlar da kopyalara gider.

history-undo-task = Eski haline döndür: { $what }

history-delete-many = { $n } değişikliğin kopyaları kalıcı olarak silinsin mi? ({ $size } boşalacak)
    .text = Modların, dünyaların ve ayarların aynı kalır. Ama bu değişiklikler artık geri alınamaz.
    .shared = Dosyalarının bir kısmı başka kayıtlarda da var: orada kalırlar ve o kayıtlar yine geri alınabilir. Modların, dünyaların ve ayarların aynı kalır, ama bu değişiklikler artık geri alınamaz.

history-newer-change = Bazı dosyalar daha sonra tekrar değişti. Yalnızca eski yedeği geri yüklersen oyunda iki sürüm kalabilir.

history-instance-limit = Oyun örneğinin kaydı Modrinth App'ten silinecek. Tekrar geri almak yalnızca dosyaları geri getirir.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name }: { $from } sürümünden { $to } sürümüne
# The game's memory in GB, before and after.
history-said-memory = oyun belleği { $from } GB yerine { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = { $names } ayarları
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = { $name } ayarları — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = oyun ayarları — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Simülasyon mesafesi
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Önceki sürümlere dönüldü: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Neden: { $why }
