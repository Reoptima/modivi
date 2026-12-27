sharing-title = Mod paketini paylaş
sharing-about = Kendi mod paketini dosyayla, resimle ya da Wi-Fi ile ver, ya da başkasınınkini al.

sharing-give = Benimkini ver

sharing-take = Başkasınınkini al

sharing-picture = Mod paketi resmi

sharing-picture-hint = En kolayı: Bir resim kopyalarım, sen de sohbete yapıştırırsın. Resmi alanın onu kopyalayıp Modivi'de “{ sharing-take-paste }” düğmesine ya da { $keys }'ye basması yeter. Resme yalnızca Modrinth'te olanlar girer.

sharing-picture-make = Resim yap

sharing-wifi = Wi-Fi ile, yakındaki bir bilgisayara

sharing-wifi-hint = Aynı Wi-Fi ağındaysanız. Her şey gider, Modrinth'te olmayan modlar bile. O bilgisayarda “Başkasınınkini al” ve “Wi-Fi ile” açılır.

sharing-wifi-start = Wi-Fi ile paylaş

sharing-file = Mod paketi dosyası

sharing-file-hint = Bu dosyayı alanın Modivi'de “{ sharing-take }” bölümünde seçmesi ya da pencereye sürüklemesi yeter — onda da aynı modlar, kaynak paketleri ve shader'lar olur. Dosya Prism'de ve Modrinth App'te de açılır.

sharing-save = Hepsini “İndirilenler”e kaydet

sharing-pick = Neyin konacağını seç…
    .tip = Paylaşmak istemediklerini çıkar ya da sadece gerekenleri al

sharing-list = Yazı olarak liste

sharing-list-hint = Adlar ve bağlantılar — sohbete göndermek için.

sharing-copy = Listeyi kopyala

sharing-copied = Liste kopyalandı — sohbete yapıştır

sharing-server = Sunucu için modlar

sharing-server-hint = Sadece sunucunun ihtiyacı olanları (mini harita, shader gibi “göz için” olanlar hariç) ayrı bir klasöre koyarım ve oraya hangi Fabric'in kurulacağını yazarım.

sharing-server-make = Sunucu için modları hazırla
sharing-server-own = Sunucu bu bilgisayarda mı? “{ own_server-title }” sayfasını aç
    .tip = Orada Modivi sunucunun modlarını seninkilerle kendisi karşılaştırır ve düzeltir

sharing-server-done = Sunucu modları hazır: { $folder }

sharing-server-failed = Olmadı: sunucu modları hazırlanamadı: { $error }

sharing-take-wifi = Wi-Fi ile

sharing-take-wifi-hint = Paketin olduğu bilgisayar yakındaysa, aynı Wi-Fi ağındaysa ve orada “Wi-Fi ile paylaş”a zaten basıldıysa.

sharing-take-wifi-find = Yakındaki mod paketlerini bul

sharing-take-picture = Resimle

sharing-take-picture-hint = Mod paketi resmini sohbetten kopyala ve “{ sharing-take-paste }” düğmesine (ya da { $keys }'ye) bas. Dosya olarak kaydedilmiş bir resmi düğmeyle seç ya da bu pencereye sürükle.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Resmi yapıştır
    .tip = Kopyaladığın resmi { $keys } gibi alıp bu paketin içinde ne olduğunu gösteririm.
sharing-take-picture-choose = Resim seç…

sharing-take-file = Dosyayla

sharing-take-file-hint = Mod paketi dosyasını (.mrpack) düğmeyle seç ya da bu pencereye sürükle. Önce neyin değişeceğini gösteririm, sonra sorarım.
sharing-take-file-choose = Mod paketi dosyası seç…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Dosya seçme penceresi doğrudan “İndirilenler”de açılır. Başka herhangi bir klasörden de seçebilirsin.

sharing-pack-saving = Mod paketi kaydediliyor…

sharing-pack-saved = Mod paketi kaydedildi: { $file }

sharing-pack-failed = Olmadı: mod paketi kaydedilemedi: { $error }

sharing-picture-name = Minecraft { $mc } için mod paketi

sharing-picture-mods = { $n } mod

sharing-picture-packs = { $n } kaynak paketi

sharing-picture-shaders = { $n } shader

sharing-picture-how = Bu resmi kopyala ve Modivi'de “{ sharing-take-paste }” düğmesine ya da { $keys }'ye bas — sende de aynı paket olur.

sharing-picture-left = { $n ->
        [1] Modrinth'te olmadığı için resme sığmadı: { $names }. Böyle bir dosya yalnızca mod paketi dosyasıyla gönderilebilir.
       *[other] Modrinth'te olmadıkları için resme sığmadı ({ $n }): { $names }. Böyle dosyalar yalnızca mod paketi dosyasıyla gönderilebilir.
    }

sharing-picture-copy = Resmi kopyala

sharing-picture-save = “İndirilenler”e kaydet

sharing-picture-copied = Resim kopyalandı — sohbete yapıştır ({ $keys })

sharing-picture-saved = Resim kaydedildi: { $file }

sharing-picture-save-failed = Olmadı: resim kaydedilemedi: { $error }

sharing-picture-too-big = Olmadı: bu kadar dosya tek bir resme sığmıyor. En iyisi bir mod paketi dosyası kaydet.

sharing-picture-empty = Olmadı: seçtiğin dosyaların hiçbiri Modrinth'te yok.

sharing-give-title = Wi-Fi ile paylaşıyorum

sharing-give-code = Mod paketi kodu

sharing-give-how = Diğer bilgisayarda Modivi'yi aç, sonra “{ main-nav-more }”, “{ sharing-title }”, “{ sharing-take }” sekmesi ve “{ sharing-take-wifi }”. Bu paket orada { $code } koduyla olacak.

sharing-give-waiting = Paketin alınmasını bekliyorum…

sharing-give-served = Verilen dosyalar: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows, Modivi'nin ağı kullanıp kullanamayacağını sorabilir. “{ $allow }” düğmesine bas, yoksa diğer bilgisayarlar seni göremez.
    [macos] macOS, Modivi'nin gelen bağlantıları kabul edip edemeyeceğini sorabilir. İzin ver, yoksa diğer bilgisayarlar seni göremez.
   *[other] Bilgisayarda güvenlik duvarı açıksa, orada Modivi'nin gelen bağlantılarına izin ver, yoksa diğer bilgisayarlar seni göremez.
}
sharing-allow-access = Erişime izin ver
sharing-cancel = İptal

sharing-give-trouble = Diğer bilgisayardan görünmüyor musun?

sharing-give-trouble-text = { $os ->
    [windows] Aynı Wi-Fi ağında olduğunuzu ve bunun misafir ağı olmadığını kontrol et. Windows ağ hakkında sorduysa ve orada “{ $cancel }”e basıldıysa, Windows ayarlarından Modivi'ye ağ izni ver: listede Modivi'yi bul ve iki kutuyu da işaretle. Bunun için bu bilgisayarda yönetici izni gerekir.
    [macos] Aynı Wi-Fi ağında olduğunuzu ve bunun misafir ağı olmadığını kontrol et. macOS ağ hakkında sorduysa ve bağlantılar reddedildiyse, macOS güvenlik duvarı ayarlarından Modivi'nin bağlantılarına izin ver. Bunun için bu bilgisayarda yönetici izni gerekir.
   *[other] Aynı Wi-Fi ağında olduğunuzu ve bunun misafir ağı olmadığını kontrol et. Bilgisayarda bir güvenlik duvarı açıksa (örneğin ufw veya firewalld), orada Modivi'nin gelen bağlantılarına izin ver.
}

sharing-give-settings = Windows ayarlarını aç

sharing-give-stopped = Wi-Fi ile paylaşım bitti: 15 dakika boyunca kimse paketi almadı.

sharing-give-failed = Olmadı: Wi-Fi ile paylaşım başlatılamadı: { $error }

sharing-give-resume-title = Wi-Fi ile paket paylaşıyordun

sharing-give-resume = Paket paylaşılırken Modivi kapandı. Paketin sonuna kadar alınabilmesi için tekrar paylaşalım mı?

sharing-give-resume-ok = Tekrar paylaş

sharing-give-resume-no = Gerek yok

sharing-take-title = Yakındaki mod paketleri

sharing-take-looking = Wi-Fi ağında paket arıyorum…

sharing-take-none = Henüz kimse yok. Kontrol et:

sharing-take-none-shared = diğer bilgisayarda “Wi-Fi ile paylaş”a basıldı ve orada bir kod görünüyor;

sharing-take-none-network = aynı Wi-Fi ağındasınız ve bu misafir ağı değil;

sharing-take-none-allowed = orada Modivi'nin ağı kullanıp kullanamayacağı sorulduysa, buna izin verilmeliydi.

sharing-take-found = Kodu o bilgisayarın ekranıyla karşılaştır ve “Al”a bas.

sharing-take-other-game = Bu paket Minecraft { $theirs } için, sende ise { $mine } var.

sharing-take-get = Al

sharing-take-failed = Olmadı: paket alınamadı: { $why }

sharing-take-unreachable = o bilgisayar cevap vermiyor. Belki paylaşım penceresi orada kapandı? Tekrar dene.

sharing-take-cut = bağlantı koptu. Tekrar dene.

sharing-take-too-big = paket çok büyük.

sharing-take-listing = Liste alınıyor…

sharing-take-unfinished = Bitmedi: Wi-Fi ile gelen paket, alınan dosyalar: { $done } / { $total }.

sharing-take-wrong = “{ $file }” dosyası listede yazdığı gibi gelmedi.

sharing-get-from-friend = Dosyalar doğrudan diğer bilgisayardan gelecek — bunun için internet gerekmez.

sharing-get-title = Wi-Fi ile mod paketi alıyorum

sharing-get-step-list = Liste

sharing-get-step-files = Dosyalar

sharing-get-step-put = Kurulum

sharing-get-step-check = Kontrol
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: tamam
sharing-get-step-now = { $step }: şimdi

sharing-get-files = Alınan dosyalar: { $done } / { $total } ({ $size } / { $all })

sharing-get-now = Şimdi: { $file }

sharing-get-waiting = O bilgisayar şu an görünmüyor. Orada Wi-Fi ile paylaşım yeniden açılana kadar bekliyorum — gelen her şey saklanıyor.

sharing-get-later = Pencereyi, hatta Modivi'yi kapatabilirsin: bir dahaki sefere aynı yerden devam ederim.

sharing-get-paused = Bitmedi: alınan dosyalar: { $done } / { $total }. Devam edilsin mi? O bilgisayarda Wi-Fi ile paylaşımın yeniden açılması gerekiyor.

sharing-get-putting = Dosyalar yerine konuyor…

sharing-get-done = Bitti! Bütün dosyalar yerinde: { $n }.

sharing-get-missing = Yerinde olmayan dosyalar: { $n } — { $names }. Tekrar deneyebilirsin.

sharing-get-continue = Devam et

sharing-get-cancel = Tamamen iptal et

sharing-pick-title = Mod paketine neler konsun

sharing-pick-hint = Paylaşmak istemediklerinin işaretini kaldır — ya da “{ windows-untick-all }”a basıp sadece gerekenleri işaretle. İşaretli modların çalışması için gerekenleri kendim koyarım.

sharing-pick-find = Ara…

sharing-pick-mods = Modlar ({ $n })

sharing-pick-libraries = Kütüphaneler ({ $n })

sharing-pick-packs = Kaynak paketleri ({ $n })

sharing-pick-shaders = Shader'lar ({ $n })

sharing-pick-needed = “{ $name }” için gerekli

sharing-pick-strange = Modrinth'ten değil: işaretsiz gider

sharing-pick-strange-picture = Modrinth'ten değil: resme giremez

sharing-strangers = Modrinth'ten olmayanlar: { $names }. { $n ->
    [one] Bu mod işaretsiz gider ve kurup kurmayacağına onu alan kişi karar verir.
   *[other] Bu modlar işaretsiz gider ve kurup kurmayacağına onları alan kişi karar verir.
}

sharing-pick-save = “İndirilenler”e kaydet ({ $n })

sharing-pick-picture = Resim yap ({ $n })

sharing-pick-wifi = Wi-Fi ile paylaş ({ $n })


sharing-import-failed = Olmadı, mod paketi açılamadı: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = bu dosya bir resim değil ya da açılamıyor

sharing-import = “{ $name }” mod paketi kurulsun mu?
    .ok = Kur
    .nothing = Kurulacak bir şey yok: bu mod paketindeki her şey sende zaten var.
    .pick = Neleri alacağını işaretle. Pakette olmayan modların yerinde kalır.

sharing-world-card-hint = Tek dosya: dünyan ve içinde oynanan modlar.

sharing-world-card-button = Dünya seç

sharing-world-take = Modlu dünya

sharing-world-take-hint = Dünya dosyasını (.mrpack ya da .zip) düğmeyle seç ya da bu pencereye sürükle. Dünya “Tek Oyunculu”da seninkilerin yanında görünür, senin dünyaların olduğu gibi kalır.
sharing-world-take-choose = Dünya dosyası seç…

sharing-world-import = “{ $world }” dünyası modlarıyla birlikte kurulsun mu?
    .alone = “{ $world }” dünyası kurulsun mu?

sharing-way-why-game = Paket “{ $theirs }” için, sende ise “{ $mine }” var: bu yüzden ayrı bir yükleme. Oyunun ve dünyaları değişmez.
sharing-way-why-mods = “{ $game }” içinde zaten kendi modların var ve paket onlarsız hazırlandı: bu yüzden ayrı bir yükleme.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Yeni yüklemenin klasörü nerede oluşturulsun

sharing-get-blocked = Antivirüsün engellediği dosya sayısı: { $n }. Tekrar indirmeyeceğim.

sharing-changed-pack = Paket değiştiyse aktarımı iptal edip paketi yeniden seç.
