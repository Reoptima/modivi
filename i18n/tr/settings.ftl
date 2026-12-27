# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = “{ $name }” ayarları
settings-mod-about = Modun kendisindeki ayarların aynısı. Kaydedilen her şey “{ history-title }” bölümünden geri alınabilir.
settings-server-about = Sunucudaki ayar dosyaları. Kaydedilen her şey bu sunucunun “{ history-title }” bölümünden geri alınabilir.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Sunucunun ve modlarının ayar dosyaları. Bozuklar en üstte: onlar yüzünden sunucu başlamayabilir. Kaydedilen her şey bu sunucunun “{ history-title }” bölümünden geri alınabilir.
settings-shader-title = Shader: “{ $name }”
settings-shader-about = Iris'teki ayarların aynısı. Oyun bu shader ile açıldığında etkili olur.
settings-all-title = Mod ayarları
settings-all-about = Tüm modların ayar dosyaları ve shader'lar. Bozuk olanlar en üstte: onlar yüzünden oyun açılmayabilir.
settings-search = Ayar bul
settings-loading = Ayarlar okunuyor…
settings-save = Kaydet
    .tip = Önce neyin değişeceğini gösterir. Eski dosya yedeğe gider ve geri getirilebilir.
settings-undo = Değişiklikleri geri al
    .tip = Her şeyi dosyada şu an yazdığı gibi geri getir
settings-undo-ask = Değişiklikler geri alınsın mı?
    .text = Her şey dosyada şu an yazdığı hâline döner.
    .stay = Kalsın
settings-changed = { $n ->
        [one] { $n } ayar değişti, henüz kaydedilmedi
       *[other] { $n } ayar değişti, henüz kaydedilmedi
    }
settings-changed-some = Kaydedilmemiş değişiklikler var
settings-defaults = Sıfırla
    .tip = Shader'ın tüm ayarlarını yapımcısının düşündüğü gibi ayarla

settings-leave = Değişiklikler kaydedilsin mi?
    .text = Ayarlar değişti ama henüz kaydedilmedi.
settings-leave-drop = Kaydetme
settings-leave-stay = Kal

settings-check = Neyin değişeceğine bak
    .text = Her şey doğru mu? Bir şey yanlışlıkla kaydıysa yanındaki “Geri al” düğmesine bas.
settings-check-warn = Bir değer uymazsa bir mod ya da shader bozulabilir ve oyun açılmayabilir. O zaman “{ history-title }” bölümünden geri alabilirsin.
settings-check-wait = Birkaç saniye bekle ve listeye bak: belki bir şey yanlışlıkla değişti
settings-check-back = Ayarlara dön
    .tip = Şimdilik hiçbir şey kaydetme
settings-check-keep = Geri al
    .tip = Eskisi gibi kalsın: { $value }
settings-check-new = Yeni ayar: { $value }
settings-check-gone = Dosyadan çıkarıldı, önceki: { $value }
settings-check-text-only = “{ $file }” dosyasındaki metin değişti.

settings-none = Bu modun Modivi'nin değiştirebileceği ayar dosyası yok.
settings-nothing-found = Hiçbir şey bulunamadı.
settings-key-tip = Dosyada: { $key }
settings-tip-range = { $from } ile { $to } arasında olabilir
settings-tip-default = Varsayılan: { $value }
settings-default = Varsayılan
    .tip = Modun düşündüğü değere döndür: { $value }
settings-on = açık
settings-off = kapalı
settings-more = { $n } tane daha göster
settings-as-text = Metin olarak
    .tip = Dosyanın tamamını yazıldığı gibi göster ve elle düzelt
settings-as-list = Liste olarak
settings-file-gone = Bu dosya henüz yok: mod, oyun açılınca onu yeniden yazar.
settings-locked = Modivi bu dosyayı değiştirmez: içindeki harfler eski usulle kaydedilmiş, kaydederken bozulurlar.
settings-only-lists = Burada sadece listeler var. Dosyayı metin olarak açıp düzeltebilirsin.
settings-not-sure = Modivi bu dosyayı tam olarak anlamıyor: yalnızca metin olarak değiştirilebilir ve Modivi içindeki hataları denetlemez.
settings-text-ok = Hata yok
settings-text-bad = { $line }. satırda hata: { $why }.

settings-broken-title = Bu dosya bozuk
settings-broken-text = { $line }. satırda hata: { $why }. Dosya böyle kaldıkça oyun açılmayabilir.
settings-back-good = Eski haline döndür
    .tip = Bu dosyanın son sağlam kopyasını geri koy — Modivi bu kopyaları kendisi saklar
settings-reset = Sıfırla
    .tip = Dosyayı yedeğe taşı: mod, oyun açılınca onu olması gerektiği gibi yeniden yazar.
settings-mend = Elle düzelt

settings-why-empty = dosya boş
settings-why-cut = dosya erken bitiyor, kapanış parantezi eksik
settings-why-quote = tırnak işaretleri kapatılmamış
settings-why-comment = bir yorum kapatılmamış
settings-why-colon = bir ayarın adından sonra iki nokta yok
settings-why-comma = iki ayar arasında virgül eksik
settings-why-extra = dosyanın sonundan sonra fazladan bir şey var
settings-why-odd = burada anlaşılmayan bir şey yazılmış

settings-shader-none = Bu shader'ın kendi ayarları yok.
settings-shader-main = Ana ayarlar
settings-shader-profile = Profil
    .tip = Shader yapımcısının hazır ayar setleri: en hızlıdan en güzeline
settings-shader-own = Özel

# In place of the lists when there is nothing in them.
settings-all-empty = Henüz ayar yok. Modlar ayar dosyalarını oyun onlarla çalışınca oluşturur.
settings-all-broken = Bozuk
settings-all-mods = Modlar
settings-all-shaders = Shader'lar
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Sunucu dosyaları
settings-all-other = Diğer dosyalar
    .text = Bu dosyalar adlarından bir modla eşleştirilemedi.
settings-all-files = { $n ->
        [one] { $n } ayar dosyası
       *[other] { $n } ayar dosyası
    }
settings-all-broken-pill = bozuk

settings-rejected = Bu değer geçersiz. Önceki değeri korudum.

## File navigation, sources and external changes
settings-unread = Dosya okunamadı. { $why }
settings-shader-new = Kaydedince dosya oluşturulacak.
settings-invalid = Değeri ve biçimi denetle.
settings-source-mod = Yazarın dil dosyası
settings-source-file = Dosyadaki yorum
settings-source-key = Modivi adı anahtardan oluşturdu.
settings-source = Adın kaynağı
settings-tip-text = Modivi ipucu · Düzenlemelerini görmek için dosyayı metin olarak aç.
settings-external = Dosya değişti veya kullanılamıyor. Taslağın bu pencerede duruyor.
settings-initial = Açıldığında
settings-on-disk = Dosyada
settings-draft = Taslak
settings-compare = Sürümleri karşılaştır
settings-take-disk = Dosyadaki değişikliklerimi at
settings-keep-mine = Değerlerimi uygula
settings-no-merge = Güvenli birleştirme yapılamıyor. Taslağı atmadan önce gerekli metni kopyala.
settings-old-copy = Sağlam kopya son değişikliklerden daha eski olabilir. Değiştirmeden önce denetle.
settings-files-changed = Düzenlenen dosyalar · { $n }
settings-files-tip = Sonraki adımda dosyaları seç. Diğer değişiklikler düzenleyicide kalır.
