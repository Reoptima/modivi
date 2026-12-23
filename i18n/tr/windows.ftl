

windows-undo = Geri al

windows-tick-all = Hepsini işaretle

windows-untick-all = İşaretleri kaldır

windows-toast-done = Bitti

windows-toast-done-n = Bitti: { $n } değişiklik

windows-toast-failed = { $line } (toplam değişiklik: { $n })

windows-toast-cancel = Vazgeç

windows-toast-undo-tip = Eski haline döndür: dosyalar yedekte bekliyor

windows-toast-hide = Gizle

windows-undo-title = Eski haline döndürülsün mü?

windows-undo-toast-note = Bu değişiklikten sonra ortaya çıkan her şey silinmez — yedeğe gider.

windows-news = Yenilikler:
windows-news-of = Yenilikler: { $name }
windows-news-fold = Yenilikler

windows-careful = Dikkat

windows-peek-waiting = Güncellemeden sonra bir şeyin bozulup bozulmayacağına bakıyorum…

windows-peek-failed = Olmadı: neyin bozulacağı kontrol edilemedi: { $error }

windows-peek-fine = Kontrol ettim: modların kendi yazdıklarına göre güncellemeden sonra hiçbir şey bozulmaz.

windows-peek-breaks = Yeni sürümlerin kendisinde böyle yazıyor: kurulu olanlarla oyun açılmaz.

windows-peek-after = Güncellemeden sonra: { $problem }

windows-peek-update-too = “{ $name }” modunu da güncelle

windows-peek-hold = “{ $name }” şimdilik güncellenmesin
    .tip = İşaretini kaldırırım. Diğer modların uygun sürümleri çıkınca sonra güncellersin

windows-peek-unread = Yeni sürümlerin hepsi okunamadı: { $errors }

windows-kept = Olduğu gibi bırakacağım ({ $n })

windows-close-launcher = Bundan önce oyunu ve Minecraft başlatıcısını kapat.

windows-close-game = Oyun şu anda açık: kapattığında hepsi yerine geçer. Bir şey ters giderse her şey “{ history-title }”nden geri alınabilir.
windows-back-anytime = Bir şey ters giderse her şey “{ history-title }”nden geri alınabilir.
windows-close-server = Bundan önce sunucuyu durdur. Bir şey ters giderse bu sunucunun “{ history-title }” penceresinden her şey geri alınabilir.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [one] Modrinth'ten olmayan bir mod kurulsun mu?
   *[other] Modrinth'ten olmayan modlar kurulsun mu?
}
    .ok = Kur
    .wait = Birkaç saniye bekle ve burada yazanı oku
    .text = Mod bir programdır: oyunda bilgisayarda her programın yapabildiği her şeyi yapabilir. { $n ->
        [one] Bu dosya Modrinth'ten değil ve Modivi'nin onu karşılaştıracağı bir şey yok:
       *[other] Bu dosyalar Modrinth'ten değil ve Modivi'nin onları karşılaştıracağı bir şey yok:
    }
    .trust = Yalnızca kimden geldiyse ona güveniyorsan kur.
    .antivirus = Kurmadan önce antivirüs her dosyayı kontrol edecek.
    .antivirus-off = Antivirüs kapalı ya da hiç yok, bu yüzden dosyaları kontrol edemez.
    .antivirus-none = Bu bilgisayarda Modivi dosyaları antivirüsle kontrol edemiyor.

windows-danger = { $n ->
    [one] Antivirüs tehlikeli bir mod buldu
   *[other] Antivirüs tehlikeli modlar buldu
}
    .text = { $n ->
        [one] Antivirüs Modrinth'ten olmayan bir modu kontrol etti ve içinde tehlikeli bir şey buldu. Modivi onu kurmadı:
       *[other] Antivirüs Modrinth'ten olmayan modları kontrol etti ve içlerinde tehlikeli bir şey buldu. Modivi onları kurmadı:
    }
    .advice = Bu { $n ->
        [one] dosyanın geldiği kişiden bir daha dosya almasan iyi olur. Dosyayı kendin de açma.
       *[other] dosyaların geldiği kişiden bir daha dosya almasan iyi olur. Dosyaları kendin de açma.
    }
    .ok = Anladım

windows-viewer-count = { $n } / { $all }

windows-viewer-next = İleri
windows-toast-in = { $what } (“{ $game }” içinde)

windows-way-own = Ayrı bir yükleme olarak
    .tip = Kendi klasörü: kendi modları, ayarları ve dünyaları. Oyunun değişmez.
windows-way-add = Modlarıma ekle
    .tip = Paketin modları "{ $game }" içindeki modlarının yanına gelir. Modların yerinde kalır.
windows-way-advice = önerilen
windows-way-name = Ad
windows-way-folder = Klasör
windows-way-other-folder = Başka bir klasör…
windows-way-mine = Oyun ayarlarımı al: tuşlar, dil, ses ve sunucu listesi
windows-way-will = Ne olacak
windows-way-will-install = Minecraft başlatıcısında kendi oyun klasörü olan "{ $name }" yüklemesi olacak.
windows-way-will-plain = Oyunun kendisini başlatıcı ilk açılışta indirir.
windows-way-will-loader = Modivi oraya Minecraft { $mc } için { $loader } { $version } kurar. Oyunun kendisini başlatıcı ilk açılışta indirir.
windows-way-will-files = Klasöre paketten { $n } dosya gelir.
windows-way-will-remove = Bu yüklemenin tamamını "{ games-title }" içinde kaldırabilirsin: hiçbir şey silinmez, klasör yedeklere gider.
windows-way-line = •  { $line }
windows-way-what = Alınacaklar: { $total } içinden { $n }
windows-way-launcher = Minecraft başlatıcısı açıksa kapat: yükleme listesini yeniden yazar.
windows-way-ok = Yüklemeyi oluştur
windows-toast-show = Göster
windows-way-where = Nerede oynanacak
windows-way-official = { games-official }
windows-way-will-modrinth = Modrinth App bu oyunu sende henüz kurmadı; bu yüzden paketi kendisi açar: oyunu kurar ve hemen bir yükleme oluşturur.
windows-way-will-theirs = Modları ve oyunun kendisini { $launcher } indirir. Yenisi Modivi'ye döndüğünde "{ games-title }" içinde görünür; kaldırma işi { $launcher } içinde yapılır.
windows-way-open = { $launcher } ile aç
windows-way-opened = { $launcher } paketle açılıyor
windows-way-not-opened = { $launcher } açılamadı
windows-way-will-install-in = { $launcher } içinde "{ $name }" yüklemesi olacak.
windows-way-will-their-loader = { $launcher }, Minecraft { $mc } için { $loader } { $version } ve oyunun kendisini ilk açılışta indirir.
windows-way-will-their-plain = { $launcher } oyunun kendisini ilk açılışta indirir.
windows-way-will-remove-in = Bu yüklemeyi { $launcher } içinden kaldırabilirsin.
windows-way-close = { $launcher } açıksa kapat: Modivi yeni yüklemeyi onun listesine yazar.
windows-way-will-their-ready = { $launcher } içinde { $loader } { $version } ile Minecraft { $mc } zaten var: yükleme hemen oynamaya hazır olur.

windows-way-archive = Başlatıcı, Modrinth dışındaki modlar dahil tüm arşivi açacak. Modivi bunları antivirüsle taramayacak. Yalnızca güvendiğin paketleri aç.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [{ $ago } çıktı](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [{ $ago } çıktı](term-fresh), ama “{ $name }” için gerekli
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Bu güncellemelerin hepsi çıkalı bir gün olmadı, bu yüzden hiçbiri işaretli değil. Yarına kadar bekleyebilir ya da gerekeni işaretleyebilirsin.
       *[no] { $n } güncelleme çıkalı bir gün olmadı, bu yüzden işaretli değil. Şimdi gerekiyorsa kendin işaretle.
    }
