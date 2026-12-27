# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Geçitler
    .tip = Nether'a giden ve geri dönen geçitler. Sağdaki sayı kaç tane olduğunu gösterir. Nereye çıktığını görmek için haritada bir geçide tıkla.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Nether'a geçit
        [overworld] Dünya'ya geçit
       *[other] Nether geçidi
    }
world_portal-looking = Geçidin nereye çıktığına bakıyorum…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Nether'daki eşi: x { $x }, z { $z } civarı
       *[overworld] Dünya'daki eşi: x { $x }, z { $z } civarı
    }
# $x, $z: the portal the game takes there.
world_portal-found = Orada zaten bir geçit var: x { $x }, z { $z }. Oyun seni oraya götürecek
world_portal-none = Yakında geçit yok: oyun yeni bir tane yapacak
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Nether'a henüz kimse gitmedi. Bu geçide girdiğinde oyun eşini x { $x }, z { $z } civarında yapacak
       *[overworld] Dünya'ya henüz kimse gitmedi. Bu geçide girdiğinde oyun eşini x { $x }, z { $z } civarında yapacak
    }
world_portal-show = Göster
    .tip = { $to ->
        [nether] Nether'ı bu noktada aç
       *[overworld] Dünya'yı bu noktada aç
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] Nether'da bu yer x { $x }, z { $z } civarında
       *[overworld] Dünya'da bu yer x { $x }, z { $z } civarında
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Buraya Dünya'dan bir geçit çıkıyor
       *[nether] Buraya Nether'dan bir geçit çıkıyor
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Oyun geçidi burada arar: her yöne { $n } blok
world_portal-taken = Oyun seni bu geçide götürecek

## More of a portal in a chunk's card
world_portal-gone = Burada artık geçit yok: Modivi haritayı okuduktan sonra kırılmış.
world_portal-one = x { $x }, y { $y }, z { $z } konumundaki geçit
world_portal-unseen = Oyun bu geçidi görmüyor: dünyanın kayıtlarında yok. Bu, dünya programlarla düzenlendiğinde olur. Söndürüp yeniden yakarsan oyun onu görür.
world_portal-either = Orada eşit uzaklıkta iki geçit var: oyun ikisinden birini seçer
world_portal-depends = Geçidin neresinde durduğuna bağlı:
world_portal-way = { $end ->
        [west] batı kenarında:
        [east] doğu kenarında:
        [north] kuzey kenarında:
        [south] güney kenarında:
       *[some] bir bölümünde:
    } { $what ->
        [place] bu yerdeki geçide
        [own] yeni geçidine
        [portal] x { $x }, y { $y }, z { $z } konumundaki geçide
        [either] x { $x }, y { $y }, z { $z } konumunda, eşit uzaklıktaki iki geçitten birine
       *[new] oyun x { $x }, z { $z } konumunda yeni bir tane yapar
    }
world_portal-mine = Kırılacak
world_portal-mine-place = Geçidin
world_portal-mine-new = Yeni geçidin

## «Где строить портал», the planner
world_portal-plan = Geçit nereye yapılmalı
    .tip = Geçidin gidiş ve dönüşte tek bir çift olarak bağlanması için nereye yapılacağını gösterir
world_portal-plan-off = Nether geçitleri yalnızca Dünya ile Nether arasında götürür: End'i ve modların boyutlarını Modivi hesaplamaz
world_portal-done = Bitti
    .tip = “{ world_portal-plan }” bölümünü kapat (Esc)
world_portal-at = { $side ->
        [nether] Nether'daki geçit
       *[overworld] Dünya'daki geçit
    }
world_portal-field = { $of ->
        [own] Yeni geçidin, { $k }
       *[place] Yer, { $k }
    }
world_portal-field-y = Geçitte dururken ayaklarının yüksekliği (açıklığın en alt sırası), F3 ekranındaki Y gibi
world_portal-copy = Kopyala
world_portal-copied = Kopyalandı
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Ya da bir geçit seç
world_portal-pick-row = x { $x }, z { $z }: { $n } blok
world_portal-ready = Hazır geçit { $w } × { $h }, { $axis } boyunca
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Oyuncudan: Nether'da { $nether } blok; Dünya'da bu { $walk } blok
           *[spawn] Doğma noktasından: Nether'da { $nether } blok; Dünya'da bu { $walk } blok
        }
       *[overworld] { $from ->
            [player] Oyuncudan: yürüyerek { $walk } blok ya da Nether üzerinden yaklaşık { $nether } blok
           *[spawn] Doğma noktasından: yürüyerek { $walk } blok ya da Nether üzerinden yaklaşık { $nether } blok
        }
    }
world_portal-there-side = { $side ->
        [nether] Nether'da
       *[overworld] Dünya'da
    }
world_portal-build = Geçidi buraya yap: x { $x }, y { $y }, z { $z }
world_portal-square = [Oyunun aradığı yer](term-portal-search): bu noktanın çevresinde { $n } × { $n } bir kare, her yükseklikte
world_portal-empty = Burada geçit yok: oyun noktanın yanına yeni bir tane yapar
world_portal-row = x { $x }, y { $y }, z { $z } konumundaki geçit: { $to ->
        [place] yere
       *[point] noktaya
    } { $n } blok{ $taken ->
        [yes] , oyun bunu seçer
       *[no] {""}
    }
world_portal-break = Kıracağım
    .tip = Bu geçit yokmuş gibi hesaplar ve nasıl kaldırılacağını anlatır
world_portal-own = Kendiminkini buraya yapacağım
    .tip = Plana bu noktada 4 × 5 çerçeve içinde 2 × 3 yeni bir geçit ekler. Yerini kutularla ya da “{ world_portal-own-elsewhere }” ile değiştir.
world_portal-along = { $axis } boyunca
world_portal-floor-fair = Oraya henüz kimse gitmedi: adil oyunda Modivi orada nasıl bir zemin olduğunu göstermez
world_portal-floor-here = Zeminin üstünde: Y { $y }
world_portal-floor = Yakındaki zemin: Y { $y }, noktadan { $n } blok { $way ->
        [higher] yukarıda
       *[lower] aşağıda
    }
world_portal-floor-set = Zemine koy
world_portal-floor-none = Noktanın yakınında zemin yok
world_portal-lava = Bu yerin altında lav var
world_portal-show-there = { $side ->
        [nether] Nether'da göster
       *[overworld] Dünya'da göster
    }
world_portal-show-place = Yeri göster
world_portal-failed = Dünya okunamadı: tekrar deneyeceğim
world_portal-to-there = Gidiş: { $what ->
        [place] bu yerdeki geçide
        [own] yeni geçidine
        [portal] x { $x }, y { $y }, z { $z } konumundaki geçide
        [either] x { $x }, y { $y }, z { $z } konumunda, eşit uzaklıktaki iki geçitten birine
       *[new] oyun x { $x }, z { $z } konumunda yeni bir tane yapar
    }
world_portal-to-there-depends = Gidiş: geçidin neresinde durduğuna bağlı
world_portal-back-from = x { $x }, y { $y }, z { $z } konumundaki geçitten:
world_portal-back = Dönüş: { $what ->
        [place] tam buraya, çift uyuyor
        [own] yeni geçidine: bu [tek yönlü bir geçit](term-portal-one-way)
        [portal] x { $x }, y { $y }, z { $z } konumundaki geçide: bu [tek yönlü bir geçit](term-portal-one-way)
        [either] x { $x }, y { $y }, z { $z } konumunda, eşit uzaklıktaki iki geçitten birine: bu [tek yönlü bir geçit](term-portal-one-way) olabilir
       *[new] oyun x { $x }, z { $z } konumunda yeni bir tane yapar: bu [tek yönlü bir geçit](term-portal-one-way)
    }
world_portal-back-depends = Dönüş: geçidin neresinde durduğuna bağlı
world_portal-pair-ok = Çift uyuyor
world_portal-fix-build = Çiftin uyması için geçidini tam olarak x { $x }, y { $y }, z { $z } konumuna yap
world_portal-fix-break = Çiftin uyması için { $side ->
        [nether] Nether'daki
       *[overworld] Dünya'daki
    } x { $x }, y { $y }, z { $z } konumundaki geçidi kır
world_portal-fix-none = Tek adımda çift olmuyor: başka bir yer dene ya da yakındaki geçitleri kır
world_portal-changes = Başka ne değişecek:
world_portal-change = { $side ->
        [nether] Nether'daki
       *[overworld] Dünya'daki
    } x { $x }, z { $z } konumundaki geçit { $was ->
        [place] bu yerdeki geçit
        [own] yeni geçidin
        [portal] x { $ox }, z { $oz } konumundaki geçit
        [new] oyunun yapacağı yeni geçit
       *[some] farklı yerler
    } yerine { $will ->
        [place] bu yerdeki geçide
        [own] yeni geçidine
        [portal] x { $wx }, z { $wz } konumundaki geçide
        [new] oyunun yapacağı yeni bir geçide
       *[some] durduğun yere göre farklı yerlere
    } götürecek
world_portal-note = { $side ->
        [nether] Nether'daki
       *[overworld] Dünya'daki
    } x { $x }, y { $y }, z { $z } konumundaki geçidi kır
world_portal-note-way = { $how ->
        [portal] Şu anda oraya x { $px }, z { $pz } konumundaki geçit götürüyor
        [here] Bu yerden { $n } blok uzakta
       *[near] Geçidinin götüreceği noktadan { $n } blok uzakta
    }
world_portal-note-take = Yanına çakmak taşı ve çelik ya da ateş topu ve 10 obsidiyen al. Öbür taraftaki geçidi kırarsan yenisini yakana kadar dönüş yolu olmaz.
world_portal-note-pick = Çerçeveyi en hızlı elmas kazma ya da netherit kazma kırar: blok başına yaklaşık 9 saniye; demir kazmayla yaklaşık 40 saniye, çıplak elle yaklaşık 4 dakika sürer. Çerçevenin köşe dışındaki herhangi bir bloğunu kır.
world_portal-note-order = Önce kendi geçidini yap ve yak, sonra bunu kır: böylece dönüş yolu hep olur.
world_portal-saved = Her şey dünyanın son kaydındaki gibi. Yalnızca Dünya ve Nether hesaplanır: End'i ve modların boyutlarını Modivi hesaplamaz.
world_portal-live = Oyun açık: dünyayı her 5 dakikada bir, tek oyunculu modda ayrıca duraklatınca (Esc) kaydeder. Az önce yaktığın ya da kırdığın geçidi Modivi kayıttan sonra görür.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Tek geçit
world_portal-mode-road = Nether'dan yol
    .tip = Dünya'daki iki yer ve aralarındaki Nether yolu: geçitleri nereye yapacağın, ne kadar gideceğin ve hangi yöne
world_portal-route-end = { $n ->
        [1] Nereden
       *[other] Nereye
    }
world_portal-route-at = { $built ->
        [yes] geçit: x { $x }, y { $y }, z { $z }
       *[no] yeni geçit: x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Ayrıntılar
    .tip = Bu yeri “{ world_portal-mode-one }” içinde aç: yakındaki geçitler, “{ world_portal-break }”, zemin, yanına alacakların
world_portal-route-of = Nether yolunun { $n }. yeri
world_portal-route-pair = { $how ->
        [ok] Çift uyuyor: Nether'da x { $x }, y { $y }, z { $z }
        [own] Çift uyuyor: Nether'da yeni geçidin x { $x }, y { $y }, z { $z }
        [new] Nether'da henüz geçit yok: oyun x { $x }, y { $y }, z { $z } noktasına 16 blok içinde yeni bir tane yapar. Tam yeri önceden söylenemez
        [cross] Çift uymuyor: oyun Nether'da { $other }. yerin geçidine götürür (x { $x }, y { $y }, z { $z })
        [cross-back] Çift uymuyor: dönüşte oyun { $other }. yere çıkarır
        [back] Çift uymuyor: dönüşte oyun x { $x }, y { $y }, z { $z } konumundaki geçide çıkarır: bu [tek yönlü bir geçit](term-portal-one-way)
        [back-new] Çift uymuyor: dönüşte oyun x { $x }, z { $z } konumunda yeni bir geçit yapar: bu [tek yönlü bir geçit](term-portal-one-way)
        [either] Nether'da x { $x }, y { $y }, z { $z } konumunda eşit yakın iki geçitten biri: oyunun hangisini seçeceği önceden söylenemez
       *[depends] Geçidin nereye çıkardığı, içinde nerede durduğuna bağlı: “{ world_portal-route-details }” kısmına bak
    }
world_portal-route-passed = { $far ->
        [yes] Oyun yeni geçidini bulamaz: x { $x }, z { $z } noktasından 16 bloktan uzakta
       *[no] Oyun yeni geçidini seçmez: x { $x }, y { $y }, z { $z } konumundaki geçit noktaya daha yakın
    }
world_portal-route-cross = Uçlar karışacak: oyunun 1. ve 2. yerin geçitlerini Nether'da aradığı kareler üst üste biniyor.
world_portal-route-fragile = 1. ve 2. yerin Nether'daki arama kareleri üst üste biniyor. { $n }. yerin Nether geçidi durdukça çiftler uyar. Onu kırarsan { $n }. yer { $other }. yerin geçidine götürür.
world_portal-route-edge = { $way ->
        [there] { $n }. yerin Nether'daki noktası dünya sınırına dayanıyor: oyun onu sınıra çeker.
       *[back] { $n }. yerin dönüş yolu dünya sınırına dayanıyor: oyun noktayı sınıra çeker ve çift uymayabilir.
    }
world_portal-route-title = Nether'daki yol
world_portal-route-straight = Dümdüz: { $dir ->
        [n] kuzeye
        [ne] kuzeydoğuya
        [e] doğuya
        [se] güneydoğuya
        [s] güneye
        [sw] güneybatıya
        [w] batıya
       *[nw] kuzeybatıya
    } { $n } blok
    .tip = F3 ekranındaki Facing satırının ilk sayısı yaklaşık { $yaw } olacak şekilde dön. Dönüşte yaklaşık { $back }.
world_portal-route-height = { $way ->
        [up] { $n } yukarı
        [down] { $n } aşağı
       *[flat] Düz
    }: Nether'daki geçitlerin yüksekliği { $a } ve { $b }
world_portal-route-height-unknown = Yolun yüksekliği, Nether'da geçitler olunca belli olur
world_portal-route-axes = x ve z boyunca { $n } blok: { $xdir ->
        [e] doğuya
       *[w] batıya
    } x { $x } noktasına kadar, sonra { $zdir ->
        [s] güneye
       *[n] kuzeye
    } z { $z } noktasına kadar
world_portal-route-compare = Nether üzerinden { $k } kat daha kısa: Dünya'da dümdüz { $w } blok
world_portal-route-compare-not = { $way ->
        [little] Nether üzerinden yalnızca biraz daha kısa
       *[not] Nether üzerinden daha kısa değil
    }: Dünya'da dümdüz { $w } blok
world_portal-route-run = Koşarak yaklaşık { $fast } { $fastm ->
        [yes] dakika
       *[no] saniye
    } ({ $slow } { $slowm ->
        [yes] dakika
       *[no] saniye
    } yerine)
world_portal-route-both = İki çiftin de kesin uyması için kendi geçitlerini Nether'da tam noktalara yap.
world_portal-route-build-both = İkisini de yapacağım
world_portal-route-over = Dünya'da { $n } blok
world_portal-route-overlap = Kareler üst üste biniyor
world_portal-route-ok = İki çift de uyuyor
world_portal-route-bad = { $n }. yer: çift uymuyor

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] 1. yeri koy: nereden çıkacaksın
           *[other] 2. yeri koy: nereye gidiyorsun
        }
        [point-again] { $n ->
            [1] 1. yeri yeniden koy: nereden çıkacaksın
           *[other] 2. yeri yeniden koy: nereye gidiyorsun
        }
        [place] Geçidin yerini koy
        [place-again] Geçidin yerini yeniden koy
        [own] { $side ->
            [nether] Kendi geçidini Nether'a koy
           *[overworld] Kendi geçidini Dünya'ya koy
        }
       *[point-own] { $n }. yerin kendi geçidini Nether'a koy
    }
world_portal-put-how = { $how ->
        [map] Haritaya ya da bir geçide tıkla.
        [keys] Oklar haritayı kaydırır, Enter ortadaki artı işaretine koyar.
        [square] Karenin içine tıkla: oyun onu orada bulur.
        [block] Bir bloğa tıkla.
        [aim] Artı işaretini bir bloğa çevir ve tıkla ya da Enter'a bas.
       *[catch] Fareyle bakmak için görünüme tıkla. Sonra artı işaretini bir bloğa çevirip tıkla. Ya da hemen Enter'a bas: ortadaki blok.
    } { $esc ->
        [mouse] Esc fareyi bırakır.
        [again] Esc olduğu gibi bırakır.
       *[off] Esc iptal eder.
    }
world_portal-put-elsewhere = { $what ->
        [point] Yolun yerleri Dünya'da konur.
        [place] { $side ->
            [nether] Bu yer Nether'da.
           *[overworld] Bu yer Dünya'da.
        }
       *[own] { $side ->
            [nether] Kendi geçidin Nether'a konur.
           *[overworld] Kendi geçidin Dünya'ya konur.
        }
    }
world_portal-put-here = { $at ->
        [portal] Buraya: geçit, x { $x }, y { $y }, z { $z }
        [gem] Buraya: yığındaki geçit, x { $x }, z { $z }
        [solid] Buraya: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Buraya: x { $x }, y { $y }, z { $z }
       *[block] Buraya: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Olduğu gibi kaldı
       *[no] Hiçbir şey konmadı
    }
world_portal-again = Yeniden koy
world_portal-put-start = Koy
world_portal-player = Oyuncunun yeri
    .tip = Dünya son kaydedildiğinde oyuncunun bulunduğu yer
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Koordinatlarla
world_portal-typed = { $k } koordinatı
world_portal-own-elsewhere = Başka yere koyacağım
world_portal-own-at-point = x { $x }, z { $z } noktasına
world_portal-place-word = Geçidin yeri
world_portal-route-state = { $state ->
        [put] koyuyorum
        [again] yeniden koyuyorum
        [wait] { $n }. yerden sonra koyacaksın
       *[none] konmadı
    }
world_portal-route-later = İki yer de konunca yol görünür.
world_portal-route-own = Nether'daki kendi geçidin · koyuyorum
world_portal-route-badge = { $n ->
        [1] 1. yer, nereden çıkacaksın. Yeniden koymak için tıkla.
       *[other] 2. yer, nereye gidiyorsun. Yeniden koymak için tıkla.
    }
world_portal-route-click = Bir yeri yeniden koymak için karttaki “{ world_portal-again }” düğmesine ya da haritada onun işaretine tıkla. Yığın kartları “{ world_portal-done }” düğmesine basınca geri gelir.
world_portal-click = Yeri ya da kendi geçidini karttaki düğmelerle yeniden koyarsın. Yığın kartları “{ world_portal-done }” düğmesine basınca geri gelir.
