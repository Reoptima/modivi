# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Bu dünyada henüz arazi yok: içinde kimse oynamadı.

## Players and marks
world_side-players = Oyuncular
world_side-player-seen = Oyunda en son { $when }
world_side-more = Daha fazla
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Haritada göster
world_side-player-things = Eşyalar
    .tip = Oyuncunun üzerindekiler, taşıdıkları ve ender sandığındakiler
world_side-player-less = Daha az
world_side-player-mode = { $mode ->
        [0] Hayatta Kalma Modu
        [1] Yaratıcı Mod
        [2] Macera Modu
        [3] Seyirci Modu
       *[other] Oyun modu bilinmiyor
    }
world_side-player-played = Bu dünyada: { $time }
world_side-player-went = Mesafe: yürüyerek, yüzerek, binerek ve uçarak { $km } km
world_side-player-mined = Kazılan blok: { $n }, bunlardan elmas cevheri: { $diamonds }
world_side-player-fights = Yenilen canlı: { $kills }, ölüm: { $deaths }
world_side-player-level = Tecrübe seviyesi: { $n }
world_side-marks = İşaretler

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Oyuncu izleri
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Açılmış sandıklar: { $n } yığın
    .text = Birinin açtığı sandıklar ve fıçılar. Değerli bir şey değil ama burada oyuncuların bulunduğunun izi: oyun sandıkları kapalı koyar. “Açılmış sandıkları bırak” işaretliyken budama onlara dokunmaz.

## The chunk clicked on the map
world_side-chunk = Yığın { $x }, { $z }
world_side-chunk-blocks = Bloklar { $x0 }, { $z0 } ile { $x1 }, { $z1 } arası
world_side-chunk-none = Burada yığın yok: oyun onu henüz yapmadı
world_side-chunk-later = Bu yer hâlâ okunuyor
world_side-chunk-spawners = Canavar çağırıcı: { $n }
world_side-chunk-opened = Açılmış sandık ya da fıçı — oyuncu izi
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Haritayı renklendir: “{ $colors }”
world_side-chunk-copy = Koordinatları kopyala
    .short = Kopyala
    .tip = Bu yığının ortasının koordinatları: x ve z. İstediğin yere yapıştır ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Kopyalandı: { $x } { $z }

## Structures
world_side-structures = Yapılar

world_side-traders-chips = Bir meslek seç: o tüccarlar listede ve haritada gösterilir
