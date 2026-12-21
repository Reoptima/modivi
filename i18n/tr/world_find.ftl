# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Bul: eşya, yaratık, yapı, x z
# Over the list while nothing is typed.
world_find-tip = Ne bulunacağını ya da bir yer yaz: 120 −340
world_find-none = Hiçbir şey bulunamadı
    .text = Başka bir kelime ya da yer dene: 120 −340
world_find-reading = Dünya hâlâ okunuyor: daha fazlası çıkacak
# The first line when a place is typed.
world_find-go = x { $x }, z { $z } konumuna git
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } yığın)
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Bloklar
world_find-blocks-all = tüm dünyada
world_find-blocks-twin = “{ $name }” ile birlikte
world_find-blocks-tip = Bir bloğu tüm dünyada ara: Modivi bu boyutta oyunun şimdiye kadar oluşturduğu tüm chunk’ları okur ve nerede olduğunu haritada gösterir.
world_find-blocks-more = { $n } tane daha: daha kesin bir kelime yaz
world_find-blocks-fair = Adil oyunda bloklar tüm dünyada aranmaz
    .tip = Adil oyun yalnızca oyuncuların kendilerinin görebildiklerini gösterir. Haritadaki “Adil oyun” düğmesiyle kapatılır.

world_find-blocks-stop = { common-stop }
    .tip = Bulunanlar haritada kalır
world_find-blocks-tick = Diğerleriyle birlikte aramak için seç ({ $keys })
world_find-blocks-hint = — birkaçını birden aramak için kutucukları işaretle ({ $keys })
world_find-blocks-find = Seçilenleri ara ({ $n })
    .tip = Seçilen blokları tüm dünyada ara: hepsinin yerleri tek listede, en yakından en uzağa
world_find-blocks-most = Bir seferde en fazla { $n } tane aranabilir
world_find-said-block = { $name }, { $on ->
        [yes] işaretli
       *[other] işaretsiz
    }. Seçilen: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Gösterilen: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] En yakın yer
        [place] En yakın yer
        [spawner] En yakın
       *[other] En yakın
    }
    .tip = { $player ->
        [yes] Oyuncuya en yakın
       *[other] Haritanın ortasına en yakın
    }
world_find-back = Önceki yer
    .tip = { $player ->
        [yes] Oyuncuya biraz daha yakın
       *[other] Biraz daha yakın
    }
world_find-next = Sonraki yer
    .tip = { $player ->
        [yes] Oyuncudan biraz daha uzak
       *[other] Biraz daha uzak
    }
world_find-at = { $k } / { $n }
world_find-said = { $what } — { $k } / { $n }
world_find-round = En uzaktaki buydu, yine en yakına dönüldü
    .back = En yakındaki buydu, şimdi en uzaktaki
world_find-off = Artık gösterme

## Structures: their sections by where they come from, their variants
world_find-source-game = Oyunun yapıları
# $name: a datapack's name (its folder or file).
world_find-source-pack = Veri paketi “{ $name }”
world_find-source-unknown = Mod ya da veri paketi bulunamadı
    .tip = Bu yapılar, artık oyun klasöründe olmayan bir mod ya da veri paketinden dünyada kaldı.
# On hovering a structure whose name is made from its id.
world_find-from-id = Mod bu yapıya ad vermiyor: ad, dosyalardaki adından alındı.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Sade
world_find-variant-n = Çeşit { $n }
world_find-variant-mountain = Dağlar
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Yaz
        [winter] Kış
        [autumn] Sonbahar
       *[spring] İlkbahar
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Birine tıkla: hepsini haritada göstereyim

world_find-things-reading = Dünyadaki sandıklar okunuyor: %{ $n }
world_find-things-full = Bu dünyada çok fazla eşya var: hepsi burada değil
world_find-sells = Satılan: { $name }
world_find-buys = Alınan: { $name }
world_find-from = { $many ->
        [one] { $n } zümrüt
       *[other] en az { $n } zümrüt
    }
world_find-xyz = x { $x }, z { $z }, yükseklik { $y }
world_find-away = { $n } blok uzakta
world_find-spot-n = { $n } adet · { $at }
world_find-spot-price = { $n } zümrüt · { $at }
world_find-then-mobs = Sonra yaratıklardakiler, en yakından başlayarak
world_find-more-places = { $n } yer daha
world_find-more-kinds = Ve { $n } tane daha: kelimeyi netleştir
world_find-ahead = İleriye bak
    .tip = Sıradaki köylülerin satacakları: dünyanın tohumundan hesaplandı
world_find-ahead-line = { $work }, { $level }, { $n }. · { $price }

world_find-hidden = { $n } tane daha — başka modlarda
world_find-show-all = Hepsini göster
world_find-at-tip = Yalnızca bir modda aramak için @ ve modun adını yaz
world_find-funnel = { suggest-title }
world_find-funnel-of = Yalnızca bir modda ara: { $name }
world_find-ticks = Yalnızca modlarda ara
    .text = Sayı: modda ne kadar bulunacağı
world_find-only-mods = Yalnızca şu moddan:
world_find-without-mods = Şu mod hariç:
world_find-unfilter = Filtreyi kaldır
world_find-unfilter-one = Filtreyi kaldır: { $name }
world_find-no-mod = Bu dünyada “{ $name }” diye bir mod yok
world_find-mod-empty = Bu dünyada “{ $name }” modundan bir şey yok
