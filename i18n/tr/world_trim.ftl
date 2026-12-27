# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Budamada gider
world_trim-here-picked = Gider: elle işaretlendi
world_trim-here-important = Gider: elle işaretlendi, ama burada önemli bir şey var
world_trim-here-pinned = Kalır: elle sabitlendi
world_trim-here-guarded = Kalır: yakında önemli bir şey var
world_trim-here-stays = { $n ->
        [0] Kalır: süreye göre hiçbir şey çıkarılmıyor
       *[other] Kalır: oyuncular burada { $n } dk'dan uzun kaldı
    }
world_trim-here-recent = Kalır: yakın zamanda biri buradaydı
world_trim-here-played = Kalır: oynanan yerlere en fazla { $n } yığın uzakta
world_trim-here-finished = Kalır: oyun burayı bitirdi
world_trim-here-unreadable = Kalır: okunamadı

## The ways to trim
world_trim-ways = Nasıl budanır
world_trim-way-gentle = Nazikçe
    .text = Yalnızca dünyanın, oyunun başlayıp bıraktığı bitmemiş kenarları.
world_trim-way-usual = Normal
    .text = Oyuncuların { $minutes } dk'dan az kaldığı ve oynadıkları yerlerden { $margin } yığından uzak yerler. Önemli şeylerin çevresindeki { $radius } yığına dokunmaz.
world_trim-way-strong = Güçlü
    .text = Oyuncuların { $minutes } dk'dan az kaldığı yerler. Önemli şeylerin çevresindeki { $radius } yığına dokunmaz.
world_trim-way-stronger = Çok güçlü
    .text = Oyuncuların { $minutes } dk'dan az kaldığı yerler. Önemli şeylerin çevresindeki { $radius } yığına dokunmaz.
world_trim-way-own = Kendi ayarın
    .text = “{ world_trim-tune }” bölümünde ayarlandığı gibi.
world_trim-tune = Ayarla
world_trim-tune-edges = “{ world_trim-way-gentle }” seçiliyken süre ve son gelinen gün sayılmaz: yalnızca bitmemiş kenarlar gider.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Bu yığın, kurallar ne derse desin kalır
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Bu yığın, kurallar onu tutsa bile gider
world_trim-card-rules = Kurallar ne derse
    .tip = Gider ya da kalır: yukarıdaki kurallar ne derse

## Trimming
world_trim-title = Araziyi budama
    .text = Oyuncuların neredeyse hiç olmadığı yerleri dünyadan çıkarır ve dünya küçülür. Biri sonra oraya giderse, oyun bu yerleri oyunculardan önceki hâliyle yeniden oluşturur.
world_trim-time = { $n ->
        [0] Süreye göre hiçbir şey çıkarma
       *[other] Oyuncuların { $n } dk'dan az kaldığı yerleri çıkar
    }
world_trim-radius = Oyuncuların, yatakların, işaretlerin ve değerli şeylerin çevresine dokunma: { $n } yığın ({ $blocks } blok)
    .tip = Yığın, dünyanın 16 × 16 bloklık bir parçasıdır. Sandıklar ve fıçılar yalnızca kendi yığınlarını korur.
world_trim-margin = { $n ->
        [0] Oynanan yerlerin çevresinde pay bırakma
       *[other] Oynanan yerlerin çevresinde { $n } yığın kalır
    }
    .tip = Oyuncuların en az yukarıdaki süre kadar kaldığı yerler. Çevrelerindeki arazi oradan görünür ve oyun ile modlar onu zaten oyuncunun çevresinde oluşturur. Bitmemiş kenarlar burada da gider.
world_trim-margin-from = { $who ->
        [mod] { $name }, oyuncunun çevresinde { $far } yığına kadar arazi oluşturur.
        [lan] { $name }, dünya “Yerel Ağda Paylaş” ile açıldığında ya da bir sunucuda çalıştığında oyuncunun çevresinde { $far } yığına kadar arazi oluşturur.
       *[game] Oyun, oyuncunun çevresinde { $far } yığına kadar arazi oluşturur: ayarlarındaki “Görüş Mesafesi” böyle.
    }
world_trim-opened = Açılmış sandıkları bırak
    .tip = Birinin yalnızca bir sandık açıp gittiği yerler. İşareti kaldırırsan onlar da gidebilir; orada yine kapalı sandıklar olur.
world_trim-age = { $n ->
        [0] Biri en son ne zaman bulunduysa fark etmez
        [7] Ve bir haftadır kimsenin olmadığı yerler
        [30] Ve bir aydır kimsenin olmadığı yerler
        [90] Ve üç aydır kimsenin olmadığı yerler
        [180] Ve altı aydır kimsenin olmadığı yerler
        [365] Ve bir yıldır kimsenin olmadığı yerler
       *[other] Ve { $n } gündür kimsenin olmadığı yerler
    }
    .tip = Yakın zamanda birinin bulunduğu yerler, orada az zaman geçirse bile kalır.
world_trim-all = Bütün boyutlarda
    .tip = { world_trim-ask-all }
world_trim-hand = Elle işaretle
    .text = “{ world_trim-tool-keep }” ya da “{ world_trim-tool-cut }” seç ve fareyi haritada gezdir. Ya da bir yığına tıkla ve kartında karar ver.
world_trim-tool-look = Bak
world_trim-tool-keep = Koru
world_trim-tool-cut = Çıkar
world_trim-tool-erase = İşaretleri sil
world_trim-brush = Fırça:
world_trim-brush-frame = Çerçeve
    .tip = Bir çerçeve sürükle veya iki köşeye tıkla. Her köşede Enter tuşuna bas. Ok tuşları merkezi bir yığın kaydırır. Esc ilk köşeyi iptal eder.
world_trim-hand-count = Sabitlenen: { $keep }, elle çıkarılacak: { $cut }
world_trim-hand-clear = İşaretleri temizle
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Geri al
    .tip = Geri al: { $step }
    .none = Geri alınacak bir şey yok.
world_trim-redo = Yinele
    .tip = Yinele: { $step }
    .none = Yinelenecek bir şey yok.
    .keys = { $redo } veya { $also }
world_trim-undone = Geri alındı: { $step }
world_trim-redone = Yinelendi: { $step }
world_trim-undo-trimmed = Budama zaten dünyaya yazıldı: “{ history-title }” bölümünden geri alınır.
# A step; $n: the chunks it changed.
world_trim-step-keep = { $n } yığında “{ world_trim-tool-keep }”
world_trim-step-cut = { $n } yığında “{ world_trim-tool-cut }”
world_trim-step-erase = { $n } yığında “{ world_trim-tool-erase }”
world_trim-step-rules = { $n } yığında “{ world_trim-card-rules }”
world_trim-step-clear = “{ world_trim-hand-clear }”
world_trim-step-spare = { $n } yığında “{ world_trim-spare }”
# $way: the way's name (world_trim-way-*).
world_trim-step-way = “{ $way }”
world_trim-step-tune = “{ world_trim-tune }” içinde bir değişiklik
world_trim-key-stays = Kalır
world_trim-key-goes = Gider
world_trim-key-guarded = Kalır: yakında önemli bir şey var
world_trim-key-pinned = Elle sabitlendi
world_trim-key-picked = Elle çıkarılacak
world_trim-key-important = Elle çıkarılacak, ama orada önemli bir şey var
world_trim-plan-chunks = { $all } yığından { $n } tanesi gider
world_trim-plan-size = Dünyanın arazisi { $size } küçülür
world_trim-plan-backup = Eski dosyalar önce yedeğe gider, böylece budama geri alınabilir.
world_trim-plan-unreadable = Okunamayan yığınlar: { $n }. Onlara dokunulmuyor.
world_trim-warn = { $n ->
        [one] Elle işaretlediğin bir yerde önemli bir şey var
       *[other] Elle işaretlediğin yerlerde önemli şeyler var
    }
world_trim-warn-time = Oyuncular orada { $time } kadar kaldı
world_trim-warn-mark = Yakında: { $what }
world_trim-warn-near = Yakında değerli bir şey var
world_trim-warn-finds = Orada var: { $what }
world_trim-spare = Önemli yerleri çıkarma
    .tip = Önemli bir şey olan yerlerden “{ world_trim-tool-cut }” işaretini kaldır. Oralar kalır.
world_trim-show = Göster
    .tip = Bu yerleri haritada göster
world_trim-spared = Önemli bir şey olan { $n } yığın kalacak
world_trim-shown = Önemli bir şey olan yerler: { $n } yığın
world_trim-trimming = Budanıyor: { $done } / { $all }
world_trim-go = Buda…
    .reading = Önce dünyanın sonuna kadar okunması gerekiyor
    .none = Çıkarılacak bir şey yok: kaydırıcıyı oynat ya da yerleri elle işaretle
    .game = Önce oyunu kapat
    .elsewhere = Bu dünya başka bir oyunun klasöründe. O oyunu Modivi'de seç, sonra budanabilir
world_trim-game-open = Oyun açık: kapat ve yeniden dene.
world_trim-done = { $n } yığın çıkarıldı, dünyanın arazisi { $size } küçüldü
world_trim-skipped = Olduğu gibi bırakılan dosyalar: { $n }.
world_trim-stopped = Oyun açık. Budama durduruldu. Kalan dosyalar değişmedi.

## The question before trimming
world_trim-ask = “{ $name }” budansın mı?
world_trim-ask-what = “{ $place }” içinde { $n } yığın gidecek. Dünyanın arazisi { $size } küçülecek.
world_trim-ask-all = Tüm boyutlar budanacak. Korunan yığınlar her boyutta kalır. Elle silme seçimi yalnızca burada geçerlidir.
world_trim-ask-again = Biri bu yerlere yeniden geldiğinde, oyun onları oyunculardan önceki hâliyle yeniden oluşturur: yapılar ve izler olmadan.
world_trim-ask-backup = Eski dosyalar yedeğe gider. Disk alanı, bu yedeği “{ history-title }” ya da “{ space-title }” bölümünde sildiğinde boşalır.
world_trim-ask-undo = “{ history-title }” bölümünden geri alabilirsin. En iyisi bu dünyada yeniden oynamadan önce: geri alma, dünyanın bu parçalarını şu anki hâlleriyle bütün olarak geri getirir.
world_trim-ask-go = Buda
world_trim-ask-wait = Birkaç saniye bekle ve gidecekleri bir kez daha gözden geçir

world_trim-close = Bu bölge kaydedilince budama durdurulup Modivi kapatılsın mı? Değişiklikleri “{ history-title }” bölümünden geri alabilirsin.
world_trim-discard = Tüm boyutlardaki elle konmuş budama işaretleri kaybolacak. Kapatılsın mı?
world_trim-finishing = Bölge kaydı tamamlanıyor…
world_trim-cancelled = Budama durduruldu. Kalan bölgeler değişmedi.
world_trim-busy = Sıradaki değişikliklerin bitmesini bekle.
