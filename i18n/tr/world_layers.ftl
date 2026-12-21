# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Harita renkleri
world_layers-colors-blocks = Bloklar
    .tip = Dünya yukarıdan, yüksekten görüldüğü gibi: çimen, su, kum, kar.
world_layers-colors-time = Oyuncuların olduğu yerler
    .tip = Renk ne kadar sıcaksa oyuncular orada o kadar uzun kaldı. Gri yerler: orada kimse durmadı.
world_layers-colors-age = Oyuncuların en son burada olduğu zaman
    .tip = Yalnızca oyuncuların bulunduğu yerler: açık renkler yakın zamanda, koyular uzun zaman önce (oyunun yeri en son kaydettiği güne göre). Kimsenin durmadığı yerler: gri.
world_layers-colors-size = Disk alanı
    .tip = Her yığının diskte ne kadar yer kapladığı. En parlaklar en ağırlarıdır.
world_layers-colors-edges = Bitmemiş kenarlar
    .tip = Turuncu yığınları oyun yalnızca yapmaya başladı: dünyanın kenarında, birinin geçtiği yerde. Hiçbir şey kaybetmeden kaldırılabilirler; biri oraya gelince oyun onları bitirir.
world_layers-colors-biome = Biyomlar
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = Haritada
world_layers-layer-marks = Oyuncular
world_layers-layer-more-marks = Yataklar, ölümler ve işaretler
world_layers-layer-opened = Açılmış sandıklar
    .tip = Oyuncuların açıp boşalttığı sandık ve fıçılar: burada bulunduklarının izleri. Sağdaki sayı: kaç yığında bulundukları.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Yalnızca Y { $y } yüksekliğindekiler görünür
world_layers-layer-deep = Yer altı yapıları
    .tip = Madenler, antik kentler, kaleler ve yerin altındaki diğer yapılar, kesik çizgiyle. Harita kesildiğinde, bu seçili olsun olmasın yalnızca onun yüksekliğindeki yapılar görünür.
world_layers-layer-spawners = Canavar çağırıcılar
    .tip = Karanlık kafesler: canavarların çıktığı yerler. Harita yakınlaştırıldığında görünür.
world_layers-layer-finds = { world-finds }
world_layers-more = Daha fazla
    .tip = Daha az gerekenler: açılmış sandıklar, yer altı yapıları, canavar çağırıcılar.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Adil oyunda gizli
# The game's keys, as switches under «Ещё».
world_layers-f3 = İmlecin yanında ayrıntılar (F3)
    .tip = Oyundaki hata ayıklama ekranı (F3) gibi: imlecin olduğu yerdeki blok koordinatları, yığın, bölge dosyası ve biyom.
world_layers-borders = Yığın sınırları (F3+G)
    .tip = Oyundaki F3+G gibi: her yakınlaştırmada yığın ızgarası ve bölge çerçeveleri.
world_layers-in-chunks = Sağdaki sayı: kaç yığında bulundukları.
world_layers-closer = Görmek için haritayı yakınlaştır
world_layers-legend-little = Az
world_layers-legend-much = Uzun
world_layers-legend-nobody = Burada kimse durmadı
world_layers-age-nobody = Burada henüz hiçbir yerde kimse durmadı.
world_layers-legend-edge = Bitmemiş yığınlar
world_layers-recent =
    { $days ->
        [7] Yalnızca son bir haftada birinin olduğu yerler
        [30] Yalnızca son bir ayda birinin olduğu yerler
        [90] Yalnızca son 3 ayda birinin olduğu yerler
        [180] Yalnızca son altı ayda birinin olduğu yerler
        [365] Yalnızca son bir yılda birinin olduğu yerler
       *[all] Birinin olduğu tüm yerler
    }
    .tip = Yalnızca yakın zamandaki yerleri görmek için sola kaydır. Gerisi gri olur.
world_layers-biome-line = { $name }: { $n } yığın
world_layers-biome-more = Ve { $n } biyom daha
world_layers-biome-less = Daha az göster
world_layers-picture = Haritayı resim olarak kaydet (F2)
    .tip = Bu boyutun tüm haritası, şimdi seçili renklerle, “İndirilenler” klasörüne resim olarak.
world_layers-picture-saving = Resim kaydediliyor…
world_layers-picture-saved = Resim “İndirilenler” klasöründe: { $file }
world_layers-picture-none = Burada henüz kaydedilecek bir şey yok.
world_layers-picture-failed = Resim kaydedilemedi: { $error }
world_layers-bare = Haritanın üstündeki her şeyi gizle (F1)
    .tip = Oyundaki F1 gibi: haritanın üstündeki her şey gizlenir, yalnızca harita kalır. Geri getirmek için F1, Esc ya da haritanın köşesindeki düğme.

## Under the pointer
world_layers-spawner = Canavar çağırıcı, yükseklik { $y }
world_layers-group = { $name } ve { $n } yapı daha
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Diğerleri: { $n }
world_layers-group-zoom = Tıkla, harita yaklaşsın: her birinin kendi işareti olur

world_layers-layer-traders = { world_things-group-traders }
    .tip = Ticaret yapan köylüler ve gezgin tüccarlar. Teklifleri görmek için simgeye tıkla.
world_layers-layer-pets = Adı olan yaratıklar ve evcil hayvanlar
    .tip = Ad etiketi olan ve evcilleştirilmiş yaratıklar
