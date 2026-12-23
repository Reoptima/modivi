beside-way-move = Geç
    .about = Bu oyunun kendisi { $to } olur. Vazgeçersen tek düğmeyle geri dönersin.
beside-way = Yanına kur
    .about = { $from } olduğu gibi kalır, { $to } ise kendi klasörü olan ayrı bir yükleme olur.
beside-title = Minecraft { $to } yanına kurulsun mu?
beside-worlds = Dünyaları yeni oyuna kopyalayacağım
    .about = { $from } sürümünde oldukları gibi kalırlar. Bundan sonra bunlar ayrı dünyalar: birinde yaptığın diğerinde görünmez.
beside-reading = Dünyalara ve ayarlara bakıyorum…
beside-lost = { $count ->
        [1] { $worlds } dünyasının kopyasında
       *[other] { $worlds } dünyalarının kopyalarında
    } şu modlardan gelen şeyler kaybolur: { $mods }. { $n ->
        [1] Bu mod
       *[other] Bu modlar
    } { $to } için henüz çıkmadı.
beside-takes = { $from } SÜRÜMÜNDEN BAŞKA NE ALINSIN
beside-take-own = Oyun ayarları ve sunucu listesi
beside-take-mods = Mod ayarları
beside-take-packs = Kaynak paketleri ve gölgelendiriciler: { $n }
beside-take-marks = Modlardan haritalar, işaretler ve şemalar
beside-down = indireceğim
    .about = { $to } için sürümü var
beside-keep = kopyalayacağım
    .about = büyük olasılıkla çalışır
beside-gone = kurmayacağım
    .about = { $to } için henüz yok
beside-names = { $names }.
beside-gone-names = { $names }. { $n ->
        [1] { $from } sürümünde kalıyor.
       *[other] { $from } sürümünde kalıyorlar.
    }
beside-wait = Onları bekle: çıktıklarında “{ main-nav-home }” sayfasında görünür
beside-room = Hepsi birlikte en çok { $need } yer kaplar, diskte { $free } boş
beside-short = Hepsi birlikte en çok { $need } yer kaplar, diskte { $lack } eksik. Gerekmeyenin işaretini kaldır ya da yer aç.
beside-close-game = Bundan önce oyunu kapat.
beside-rest = modlar ve ayarlar
beside-carried = İşaretlenen her şey { $version } sürümünden kopyalandı
beside-made = Minecraft { $to } artık { $from } sürümünün yanında kurulu
beside-made-official = Minecraft başlatıcısında “{ $name }” yüklemesi belirdi. Oyunun kendisini “Oyna”ya ilk bastığında indirir.
beside-made-theirs = { $launcher } içinde “{ $name }” örneği belirdi. Oyunun kendisini ilk başlatmada indirir.
beside-made-mods = İçinde { $n } mod{ $own ->
        [yes] {" "}ve oyun ayarların var.
       *[no] {" "}var.
    }
beside-made-worlds = { $n ->
        [1] { $names } dünyası kopyalandı.
       *[other] { $names } dünyaları kopyalandı.
    }
beside-made-old = { $from } değişmedi: aynı modlar, ayarlar ve dünyalar.
beside-made-failed = { $n } mod inmedi. Kalanını “{ queue-title }” içinde “{ ui-retry }” düğmesiyle indirebilirsin.
beside-made-gone = { $to } için henüz çıkmadı: { $names }. Yeni oyunda { $n ->
        [1] bu mod yok
       *[other] bu modlar yok
    }{ $wait ->
        [yes] , { $n ->
            [1] çıktığında
           *[other] çıktıklarında
        } “{ main-nav-home }” sayfasında görünür.
       *[no] .
    }
beside-made-now = Modivi'de şu anda { $from } açık. İstediğin zaman geçebilirsin: “{ main-nav-home }” sayfasında oyunun adına tıkla.
beside-made-open = { $to } sürümünü Modivi'de aç
beside-made-stay = { $from } sürümünde kal
beside-remove-theirs = Örnek { $launcher } içinden kalkar: modları, ayarları ve dünyaları Modivi yedeklerine taşınır. Hiçbir şey silinmez, “{ history-title }” içinden geri getirebilirsin.
beside-played = Bu dünyalarda orada oynandı bile
    .about = Klasörle birlikte giderler. { $from } sürümünde eski dünyalar kalır, yeni oyunda yapılanlar olmadan.
