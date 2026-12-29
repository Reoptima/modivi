crash-what-block = blok

crash-what-mob = canlı

crash-what-item = eşya

crash-what-picture = resim

crash-when = { $day } { $month ->
        [1] Ocak
        [2] Şubat
        [3] Mart
        [4] Nisan
        [5] Mayıs
        [6] Haziran
        [7] Temmuz
        [8] Ağustos
        [9] Eylül
        [10] Ekim
        [11] Kasım
       *[12] Aralık
    }, { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = Bilgisayarın [RAM belleği](term-ram) yetmedi ve [Java](term-java) durmak zorunda kaldı. Oyundan önce tarayıcıyı ve diğer ağır programları kapat.

crash-pc-memory-too-much = Bilgisayarın [RAM belleği](term-ram) yetmedi ve [Java](term-java) durmak zorunda kaldı. Oyundan önce tarayıcıyı ve diğer ağır programları kapat. Bir de oyuna çok fazla bellek verilmiş: bilgisayarın { $pc } GB'ından { $now } GB. Ona { $give } GB bırakmak daha iyi.

crash-memory-give = Oyunun [belleği](term-game-memory) yetmedi: en fazla { $now } GB alabiliyordu. Ona { $give } GB ver — bilgisayarda { $pc } GB var, diğer programlara da yeter.

crash-memory-max = Oyunun [belleği](term-game-memory) yetmedi ama ona daha fazla veremezsin: şu an { $now } GB alıyor, bilgisayarda ise toplam { $pc } GB var. Oyun ayarlarında görüş mesafesini azaltmak ya da daha az mod kullanmak yardımcı olur.

crash-memory-launcher = Oyunun [belleği](term-game-memory) yetmedi. Ona daha fazlasını ver: Minecraft başlatıcısında “Kurulumlar”ı aç, sürümünü seç, “Daha fazla seçenek”e bas ve “[JVM bağımsız değişkenleri](term-jvm-args)” içinde -Xmx'ten sonraki sayıyı artır (-Xmx6G, 6 GB demek).

crash-memory-launcher-had = Oyunun [belleği](term-game-memory) yetmedi (en fazla { $mb } MB vardı). Ona daha fazlasını ver: Minecraft başlatıcısında “Kurulumlar”ı aç, sürümünü seç, “Daha fazla seçenek”e bas ve “[JVM bağımsız değişkenleri](term-jvm-args)” içinde -Xmx'ten sonraki sayıyı artır (-Xmx6G, 6 GB demek).

crash-memory-other = Oyunun [belleği](term-game-memory) yetmedi. Ona daha fazlasını ver: { $launcher } içinde bu oyun örneğinin ayarlarını aç ve belleği artır.

crash-memory-other-had = Oyunun [belleği](term-game-memory) yetmedi (en fazla { $mb } MB vardı). Ona daha fazlasını ver: { $launcher } içinde bu oyun örneğinin ayarlarını aç ve belleği artır.

crash-java-mod = “{ $name }” modu Minecraft'ın daha yeni bir sürümü için yapılmış: [Java](term-java) { $need } istiyor, oyun ise Java { $have } ile çalışıyor. Oyununa uygun sürümünü kur.

crash-java-some = Bir mod Minecraft'ın daha yeni bir sürümü için yapılmış: [Java](term-java) { $need } istiyor, oyun ise Java { $have } ile çalışıyor. Oyun sürümüne uygun modları kur.

crash-java-newer = Bir mod seninkinden daha yeni bir Minecraft sürümü için yapılmış. Oyun sürümüne uygun modları kur.

crash-missing-in-game = { $who ->
        [named] “{ $name }” modu
       *[some] Bir mod
    } oyunun içinde olmayan bir şey arıyor: başka bir Minecraft sürümü için yapılmış. Oyununa uygun sürümünü kur.

crash-missing-in-mod = { $who ->
        [named] “{ $name }” modu
       *[some] Bir mod
    } “{ $owner }” modunda olmayan bir şey arıyor: sürümleri birbirine uymuyor. İkisini de güncelle — ya da yakın zamanda güncellediysen “{ $owner }” modunun eski sürümünü geri getir.

crash-missing-mod = { $who ->
        [named] “{ $name }” modu
       *[some] Bir mod
    } başka bir modun bir parçasını ({ $part }) arıyor ama yok. Büyük ihtimalle bir mod daha gerekiyor: modun sayfasında neyi istediği yazar.

crash-mixin = “{ $name }” modu kodunu oyuna ekleyemedi. Mod başka bir Minecraft sürümü için yapılmışsa ya da başka bir modu engelliyorsa böyle olur. Güncelle — ya da kapat.

crash-loading = “{ $name }” modu yüklenmedi ve oyun durdu. Mod başka bir Minecraft sürümü için yapılmışsa ya da içinde hata varsa böyle olur. Güncelle — ya da kapat.

crash-disk-full = Diskte yer kalmadı, oyun dosya yazamadı. Yer aç: “{ space-title }” bölümünde en çok neyin yer kapladığı görünür.

crash-gpu = Oyun zayıf ekran kartı “{ $used }” ile çalıştı, oysa bilgisayarda daha güçlüsü var — “{ $better }”. { $os ->
    [windows] Minecraft için onu aç: Windows grafik ayarlarında “{ $browse }” düğmesine bas, { $java ->
            [found] oyunun Java'sını seç (yolu düğmeyle kopyalayabilirsin)
           *[unknown] oyunu açan javaw.exe dosyasını seç
        } ve “{ $high }” seçeneğini seç.
    [macos] Oyunun güçlü olanı kullanması için macOS pil ayarlarında otomatik grafik geçişini kapat.
   *[other] Oyunu güçlü kartla başlat: Birçok başlatıcıda bunun için bir ayar var; yoksa DRI_PRIME=1 ortam değişkeni işe yarar (NVIDIA kartta prime-run komutu).
}
crash-browse = Gözat
crash-high-performance = Yüksek performans

crash-driver = Bozulan oyunun kendisi değil, ekran kartının sürücüsü. Çoğunlukla ekran kartı üreticisinin sitesinden güncel sürücüyü kurmak yardımcı olur.

crash-driver-vendor = Bozulan oyunun kendisi değil, ekran kartının sürücüsü. Çoğunlukla { $vendor } sitesinden güncel sürücüyü kurmak yardımcı olur.

crash-maximum = { $rule } veya öncesi
crash-fabric-missing = O sırada { $owner } için gereken { $target } eksikti.
crash-fabric-conflict = { $owner } ile { $target } uyumsuz. O sırada { $found } sürümü yüklüydü.
crash-fabric-version = { $owner } için { $target } gerekiyordu. O sırada { $found } sürümü yüklüydü.
crash-fabric-unknown = { $name } — etkin sürüm doğrulanamadı
crash-fabric-now = Şu anda oyunda · { $list }
crash-startup = Mod yükleyicisi oyunu açmayı reddetti: bazı modlar eksik ya da birbirine uymuyor. “Oyunum” sayfasına bak — büyük ihtimalle bunu düzeltecek bir düğme orada.

crash-shaders-not-it = Shader'ların suçu yok: oyun onlarla da onlarsız da çöktü.

crash-shaders-on = Çökme sırasında şu shader'lar açıktı: { $names }.

crash-shaders-try = Çökme sırasında şu shader'lar açıktı: { $names }. Başka bir shader dene ya da shader'sız oyna — çökme kaybolursa sorun onlardadır.

crash-suspect-gone = “{ $name }” modu o zamandan beri kaldırılmış. Çökme tekrarlanmıyorsa sorun ondaydı.

crash-suspect-updated = “{ $name }” modu o zamandan beri güncellendi (önceki: { $then }, şimdiki: { $now }) — hata düzelmiş olabilir.

crash-suspect-off = “{ $name }” modunu kapat ve oyunda aynı adımları tekrarla. Sonra modu yeniden açıp sonucu karşılaştır.

crash-suspect-several = Rapora bakılırsa bu modlardan hangisinin suçlu olduğu belli değil. Tek tek dene, “{ $name }” moduyla başla: onu kapat, oyunda aynı adımları tekrarla ve yeniden aç. Modlardan biri kapalıyken çökme olmuyorsa sorun büyük olasılıkla ondadır.

crash-no-suspect = Rapora bakılırsa hangi modun suçlu olduğu belli değil. Çökme tekrarlanırsa raporu aç ve mod paketini hazırlayana ya da modun yapımcısına göster.

crash-only-engine = Hatada sadece hemen her şeyin içinden geçtiği modlar görünüyor — kendileri nadiren suçlu olur. Çökme tekrarlanırsa raporu bunlardan birinin yapımcısına göster.

crash-pack = Bir de “{ $name }” kaynak paketini bir süre kapatabilirsin: oyunun çöktüğü şeyi o değiştiriyor.
