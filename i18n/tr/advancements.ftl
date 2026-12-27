# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Siyah
        [cat-black] Siyah beyaz
        [cat-british_shorthair] British shorthair
        [cat-calico] Üç renkli
        [cat-jellie] Jellie
        [cat-persian] İran
        [cat-ragdoll] Ragdoll
        [cat-red] Kızıl
        [cat-siamese] Siyam
        [cat-tabby] Tekir
        [cat-white] Beyaz
        [wolf-ashen] Kül rengi
        [wolf-black] Siyah
        [wolf-chestnut] Kestane
        [wolf-pale] Solgun
        [wolf-rusty] Pas rengi
        [wolf-snowy] Kar beyazı
        [wolf-spotted] Benekli
        [wolf-striped] Çizgili
        [wolf-woods] Orman
        [frog-cold] Soğuk
        [frog-temperate] Ilıman
        [frog-warm] Sıcak
       *[other] { $name }
    }

## The tab

advancements-reading = Oyunun ve modların gelişimleri okunuyor…
advancements-lost = Oyunun dosyası bulunamadı; gelişimlerin adları ve koşulları onun içinde. Oyunu bir kez başlat ve dünyayı yeniden aç.
advancements-old = Oyunun bu sürümünde henüz böyle gelişimler yok: 1.12 sürümünde geldiler.
advancements-empty = Bu oyunda adı olan hiçbir gelişim yok.
advancements-page-left = Geriye kalanlar
advancements-page-days = Geçmiş
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Dünyanın özeti…
    .tip = Saklamak ya da arkadaşlarına göstermek için bir resim: bu dünyadan bir manzara, sayılar ve gelişimler.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Kimin gelişimleri: { $name }
advancements-you = bu sensin
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Diğer oyuncular

## The tiles and the lists

advancements-all = Hepsi birlikte
advancements-of = { $n } / { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = { $n } mod daha
advancements-rest = { $n } tane daha
advancements-nearly = Bitmek üzere
advancements-nearly-none = Henüz hiçbir şeye başlanmamış. Yapılabilecek her şeyi görmek için yukarıdan oyunu ya da bir modu seç.
advancements-hidden = Gizli gelişimler: { $n }. Yapıldıklarında oyun onları gösterir.
advancements-unknown = { $n } gelişim daha yapılmış ama adları burada yok: büyük ihtimalle şu an oyunda olmayan modlardan geliyorlar.

## One advancement

advancements-done = yapıldı
advancements-done-on = { $date } tarihinde yapıldı
advancements-date = { $date } { $year }
advancements-not-yet = henüz değil
advancements-left = { $n } kaldı
advancements-found = { $all } içinden { $n } tamam
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Eksik olanlar: { $names }
advancements-lacking = Eksik olanlar
advancements-any = Herhangi biri yeter
advancements-or = { $a } veya { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } veya diğer { $n } seçenekten biri
advancements-show = Göster
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] yemen gerek
        [beat] alt etmen gerek
        [breed] çiftleştirmen gerek
        [tame] evcilleştirmen gerek
        [get] bulman gerek
        [make] yapman gerek
        [put] yerleştirmen gerek
       *[visit] gitmen gerek
    }

## Where a biome is

advancements-land-way = { $dir ->
        [n] kuzeye
        [ne] kuzeydoğuya
        [e] doğuya
        [se] güneydoğuya
        [s] güneye
        [sw] güneybatıya
        [w] batıya
       *[nw] kuzeybatıya
    } { $n } blok
advancements-land-here = hemen yakında
advancements-land-seen = keşfedilen arazide var
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = keşfedilen arazide yok
advancements-land-under = yer altında, haritada görünmez
advancements-land-looking = haritada aranıyor…
advancements-fair = Adil oyun açık: yalnızca oyuncuların gittiği yerlerde aranıyor.

## The days

advancements-days-none = Gelişimlerin yapıldığı günler burada görünecek.
advancements-day = { $n } gelişim
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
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
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] pazartesi
        [2] salı
        [3] çarşamba
        [4] perşembe
        [5] cuma
        [6] cumartesi
       *[7] pazar
    }
