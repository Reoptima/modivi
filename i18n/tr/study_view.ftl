study_view-name = İncele
    .tip = Cetvel ve çerçeve: iki yer arasında kaç blok var, çerçevenin içinde ne var, cevher nerede ve ne büyüyor.
study_view-done = Bitti
    .tip = Cetveli ve çerçeveyi kapat (Esc)
study_view-ruler = Cetvel
study_view-frame = Çerçeve
study_view-hint = { $mode ->
        [fly] Nişangâhı bir bloğa getir ve tıkla ya da Enter'a bas:
       *[orbit] Bir bloğa tıkla ya da üzerine gelip Enter'a bas:
    } { $what ->
        [ruler] { $step ->
            [second] bu, cetvelin ikinci noktası olur.
           *[first] bu, cetvelin ilk noktası olur.
        }
       *[frame] { $step ->
            [second] bu, çerçevenin ikinci köşesi olur.
           *[first] bu, çerçevenin ilk köşesi olur.
        }
    } { $mode ->
        [fly] Esc fareyi bırakır, bir daha Esc kapatır.
       *[orbit] Esc kapatır.
    }

study_view-said-point = Nokta: x { $x }, y { $y }, z { $z }
study_view-said-frame = Çerçeve { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Nokta { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = İki bloğa tıkla, cetvel aralarında ne kadar olduğunu gösterir.
study_view-diff = Fark
study_view-with-ends = Uçlarla birlikte blok
study_view-along-x = x boyunca (doğu–batı)
study_view-along-y = y boyunca (yükseklik)
study_view-along-z = z boyunca (güney–kuzey)
study_view-straight = Düz çizgide: { $tenth ->
        [0] { $whole } blok
       *[other] { $whole },{ $tenth } blok
    }
study_view-copy-points = Koordinatlar
    .tip = İki noktanın koordinatlarını kopyala
study_view-go-second = İkinci noktaya git
    .tip = 3D görünüm ikinci noktaya gider.
study_view-reset = Sıfırla
study_view-copied = Kopyalandı

study_view-frame-hint = İki bloğa tıkla: bunlar çerçevenin köşeleri olur. İçindeki her şey sayılır, kayanın içindekiler de.
study_view-frame-second = Şimdi ikinci köşeye tıkla.
study_view-size = { $x } × { $y } × { $z }, { $cells } hücre
study_view-sides = Kenarlar
    .tip = Çerçevenin her kenarını tam blok sayısı kadar kaydır
study_view-new = Yeni çerçeve
    .tip = Bu çerçeveyi kaldırıp başkasını koy
study_view-edge = Çerçeve daha öteye gidemez: yüklenmiş bloklar orada bitiyor. Görünümü kaydır ya da “{ world_map-3d-looks }” içinde daha büyük bir alan seç.
study_view-reading = İçindekiler sayılıyor…
study_view-west = Batı
study_view-east = Doğu
study_view-bottom = Alt
study_view-top = Üst
study_view-north = Kuzey
study_view-south = Güney
study_view-less = { $side }: bir blok az
study_view-more = { $side }: bir blok fazla
study_view-handle = { $side }: çerçevenin bu kenarını kaydırmak için sürükle

study_view-tab-blocks = Bloklar · { $n }
study_view-tab-things = Eşyalar · { $n }
study_view-tab-ore = Cevher · { $n }
study_view-tab-farm = Çiftlik

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } deste
       *[other] { $stacks } deste ve { $rest }
    }
study_view-copy-list = Liste olarak kopyala
    .tip = Listeyi notlara ya da sohbete yapıştırmak için kopyala

study_view-total = Toplam { $n } blok: { $slots } yuva{ $fits ->
        [1] , envantere sığar.
       *[0] , bu { $boxes } shulker kutusu eder.
    }
study_view-blocks-note = Oyundaki gibi sayıldı: kapı ve yatak iki hücre için bir eşya, çift basamak iki basamak. Hava, su ve lav sayılmaz.

study_view-holders = Çerçevede { $n } kap
study_view-things-note = Shulker kutularının içindekilerle birlikte. Bir eşyaya tıkla, çerçeve nerede olduğunu gösterir.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = en çok { $at } arasında
study_view-ore-by-height = Yüksekliğe göre { $name }
study_view-ore-deep = Kayrak taşında: { $n }
study_view-ore-all = Tüm cevherleri göster
study_view-ore-note = Çerçevenin içinde yalnızca cevher görünür. Bir cevhere tıkla: yalnızca o kalır, altında da hangi yükseklikte olduğu görünür.

study_view-mobs = Hayvanlar ve diğer canlılar
study_view-young = { $n } yavru
study_view-crops = Ekinler
study_view-ripe = { $n } olgun
study_view-farm-note = Olgun: artık hasat edilebilir.

study_view-saved = Her şey dünyanın son kaydındaki gibi.
