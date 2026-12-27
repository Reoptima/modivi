# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Haritayı fareyle sürükle, tekerlek yaklaştırır ve uzaklaştırır. Orada ne olduğunu görmek için bir yere tıkla.
# The scale's line: $n blocks.
world_map-scale = { $n } blok

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Katmanlar
    .tip = Haritanın renkleri ve üzerinde gösterilecekler
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Adil oyun
    .on = Hayatta kalmadaki gibi harita: oyuncuların görebildiği arazi ve yaklaştıkları yapılar. Gerisi sisin altında; yer altı ve canavar çağırıcılar yok, kesit yalnızca Nether'da. Hepsini göstermek için tıkla.
    .off = Haritayı hayatta kalmadaki gibi göster: oyuncuların göremediği yerlerde sis, yer altı, canavar çağırıcılar ve yaklaşmadıkları yapılar olmadan.
# Under the pointer, over land in fair play's fog.
world_map-fog = Siste: oyuncular hiç bu kadar uzağı görmedi
world_map-bare-back = Her şeyi haritaya geri getir (F1 ya da Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Hareket düğmeleri
    .tip = Oklar, dönme, yukarı ve aşağı, yaklaşma ve uzaklaşma düğmelerle; fareyi ya da tuşları kullanmakta zorlananlar için. Fare ve tuşlar onlarsız da çalışır.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = İpucu
    .tip = Alttaki ipucunu göster ya da gizle
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listeler
    .tip = Oyuncular, işaretler, yapılar, değerli olanlar ve oyuncu izleri
# For a screen reader: the map's name, and what is said after it.
world_map-map = Dünya haritası
    .tip = Ok tuşları haritayı kaydırır, artı ve eksi yakınlaştırıp uzaklaştırır, Home oyuncuya gider, M 3D görünümü açar. Haritadaki her şey “{ world_map-lists }” içinde de var.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = Bu dünyada kaydedilmiş arazi yok; haritada gösterilecek bir şey yok.
    .old = Bu dünyanın arazisi oyunun çok eski sürümlerinin (1.2 öncesi) biçiminde kaydedilmiş; Modivi bunu çizemez.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Oyuncuya git (Home)
    .none = Bu boyutta oyuncu yok
world_map-whole = Tüm dünya
world_map-nearer = Yakınlaştır (+)
world_map-farther = Uzaklaştır (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Haritayı sola kaydır (sol ok)
world_map-up = Haritayı yukarı kaydır (yukarı ok)
world_map-down = Haritayı aşağı kaydır (aşağı ok)
world_map-right = Haritayı sağa kaydır (sağ ok)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Yükseklik
world_map-height-top = Yüzey
    .tip = Arazi yukarıdan, gökyüzünden görüldüğü gibi.
world_map-height-whole = Bütünü
    .tip = Kesitsiz, Nether'ın tamamı.
world_map-height-slice = Kesit
    .tip = Bu yüksekliğin altındakini gösterir; Xaero'nun mini haritasının mağaralarda yaptığı gibi.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D görünüm (M): seçilen yığının çevresi (deneme)
    .back = Haritaya dön (M veya Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Dünyanın bir parçası 3D
    .tip = Oklar ve W A S D kaydırır, Q ve E döndürür, R ve F eğer, artı ve eksi yaklaştırır ve uzaklaştırır, C görüşü yakınlaştırır, M veya Esc haritaya döner.
# Along the view's bottom.
world_map-3d-hint = Taşımak için sürükle, döndürmek için sağ tuşla sürükle; tekerlek yaklaştırır ve uzaklaştırır. C görüşü yakınlaştırır, M haritaya döner.
world_map-3d-making = Bölge hazırlanıyor…
world_map-3d-empty = Burada kayıtlı arazi yok — gösterilecek bir şey yok.
world_map-3d-unsupported = Bu bilgisayarın ekran kartı 3D görünümü gösteremiyor.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = { $n } × { $n } yığınlık bir bölge göster
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Sola döndür (Q)
world_map-3d-right = Sağa döndür (E)
world_map-3d-up = Yukarıdan bak (R)
world_map-3d-down = Yandan bak (F)
world_map-3d-move-left = Sola kaydır (sol ok veya A)
world_map-3d-move-ahead = İleri kaydır (yukarı ok veya W)
world_map-3d-move-back = Geri kaydır (aşağı ok veya S)
world_map-3d-move-right = Sağa kaydır (sağ ok veya D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Mesafe
    .tip = Çevredeki arazi her yöne yaklaşık { $n } blok görünür. Ne kadar yakınsa ekran kartı için o kadar kolay.
world_map-3d-reach-near = Yakın
world_map-3d-reach-middle = Orta
world_map-3d-reach-far = Uzak
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Yörünge
    .tip = Kamera baktığı noktanın etrafında döner
world_map-3d-fly = Uçuş
    .tip = Oyundaki seyirci gibi kendin uç: W A S D, Boşluk yukarı, Shift aşağı
# A tick while flying: off, one walks.
world_map-3d-through = Blokların içinden
    .tip = İşareti kaldır (ya da N'ye bas): Yaratıcı moddaki gibi uçarsın; duvarlar seni durdurur, iki kez Boşluk yere indirir ya da havalandırır.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D görünüm
    .tip = Gökyüzü ve günün saati, güzel grafikler, neyin gösterileceği ve kalite.
world_map-3d-sky = Gökyüzü
world_map-3d-show = Göster
world_map-3d-quality = Kalite
world_map-3d-own = Özel
world_map-3d-parts = Alan ve uzaklık
world_map-3d-light-fancy = Güzel grafiklerle ışık hep açıktır.
world_map-3d-hour-strip = Güneşi sürükle: günün saati. Ok tuşları çeyrek saat ilerletir.
world_map-3d-saving = Tasarruf
    .tip = Daha az bellek ve ekran kartına daha az iş: 8 × 8 alan, yalnızca yakın arazi.
world_map-3d-usual = Normal
    .tip = 16 × 16 alan, tüm uzak arazi, yakın kısmı bloklardan.
world_map-3d-full = Tam
    .tip = “Normal” gibi, ayrıca bloklardan arazi çok daha uzağa kadar görünür.
world_map-3d-size = Alan
world_map-3d-fine = Uzaktaki arazi
    .tip = Çevrede { $n } bloğa kadar dokulu gerçek bloklar ve ağaçlar (0: yalnızca renk ve yükseklik)
world_map-3d-fine-plain = Basit
world_map-3d-fine-blocks = Bloklardan
world_map-3d-fine-all = Bloklardan, daha uzak
world_map-3d-things = Canlılar ve eşyalar
    .tip = Hayvanlar, canavarlar, köylüler, askılıklar, çerçeveler, tablolar ve yerdeki eşyalar; oyunun kaydettiği yerde.
world_map-3d-roof = Nether tavanı
    .tip = Tüm Nether'ın üstündeki katman kayası tabakası ve üzerindekiler. Tavan olmadan yukarıdan altındaki mağaralar görünür.
world_map-3d-thing-baby = Yavru
world_map-3d-thing-tame = Evcil
world_map-3d-thing-health = Can: { $n }
world_map-3d-thing-wears = Üzerinde: { $list }
world_map-3d-thing-inside = İçinde: { $list }
world_map-3d-hour = Günün saati
    .tip = Yalnızca bu görünümde: dünyanın kendisinde bir şey değişmez.
world_map-3d-hour-plain = Hep aydınlık
world_map-3d-hour-world = Dünyadaki gibi
world_map-3d-hour-dawn = Gün doğumu
world_map-3d-hour-noon = Gündüz
world_map-3d-hour-dusk = Gün batımı
world_map-3d-hour-night = Gece
world_map-3d-fancy = Güzel grafikler
    .tip = Güneş gölgeleri, yumuşak ışık, dalgalar ve yansımalar, bulutlar, hava durumu. Ekran kartı çok daha fazla çalışır ve Modivi daha çok bellek kullanır.
world_map-3d-fancy-none = Bu bilgisayarın ekran kartı güzel grafikleri gösteremiyor.
world_map-3d-weather-clear = Açık
world_map-3d-weather-cloudy = Bulutlu
world_map-3d-weather-rain = Yağmur
world_map-3d-weather-snow = Kar
world_map-3d-shoot = Düğmeler olmadan görüntü, İndirilenler klasörüne (F2)
world_map-3d-light = Oyundaki gibi ışık
    .tip = Meşaleler, lav ve pencereler dünyada kayıtlı olduğu gibi parlar. Mağaralar hiçbir zaman tamamen karanlık olmaz.
world_map-3d-moving = Su, ateş, yapraklar ve çimen hareket eder
    .tip = Bu açıkken ekran kartı sürekli çalışır.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = İçindekileri görmek için tıkla
world_map-3d-chest-right = İçindekileri görmek için sağ tıkla
world_map-3d-chest-player-click = Yanındakileri görmek için tıkla
world_map-3d-chest-player-right = Yanındakileri görmek için sağ tıkla
world_map-3d-chest-none = Burada açılacak bir şey yok.
world_map-3d-chest-player = Oyuncu
world_map-3d-chest-worn = Giyilen
world_map-3d-chest-hand = Diğer el
world_map-3d-chest-carried = Envanter
world_map-3d-chest-ender = Ender sandığı
world_map-3d-chest-ender-of = Ender sandığı: { $who }
world_map-3d-chest-more = Eller ve diğerleri
world_map-3d-chest-taken = { $all } yuvadan { $n } tanesi dolu
world_map-3d-chest-hint = Köşedeki küçük kareler, içinde bir şey olduğunu gösterir. Açmak için tıkla; geri dönmek için Esc.
world_map-3d-chest-free = { $name }: boş
world_map-3d-chest-look = { $name } (yalnızca görünüş için)
world_map-3d-chest-place = { $place ->
    [head] Baş
    [chest] Gövde
    [legs] Bacaklar
    [feet] Ayaklar
   *[hand] Diğer el
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Dayanıklılık: { $left } / { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } blok
world_map-3d-north = Kuzeye dön
world_map-3d-surface = Yüzeye
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, { $way ->
        [north] kuzeye
        [east] doğuya
        [south] güneye
       *[west] batıya
    } bakıyor
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, { $way ->
        [north] kuzeye
        [east] doğuya
        [south] güneye
       *[west] batıya
    } bakıyor, saniyede { $speed } blok
# Buttons while flying.
world_map-3d-rise = Yukarı (Boşluk)
world_map-3d-sink = Aşağı (Shift)
world_map-3d-faster = Daha hızlı (artı veya tekerlek)
world_map-3d-slower = Daha yavaş (eksi veya tekerlek)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Fareyle etrafa bakmak için görünüme tıkla, Esc bırakır. Uçmak için W A S D, Boşluk ve Shift yukarı ve aşağı, Ctrl daha hızlı, tekerlek hızı değiştirir, C görüşü yakınlaştırır, M haritaya döner. { $mode ->
        [through] N: Yaratıcı moddaki gibi blokların arasında uç.
       *[soars] Yürümek için iki kez Boşluk, blokların içinden geçmek için N.
    }
world_map-3d-walk-hint = Fareyle etrafa bakmak için görünüme tıkla, Esc bırakır. Yürümek için W A S D, zıplamak için Boşluk, koşmak için Ctrl, eğilmek için Shift, yakından bakmak için C, haritaya dönmek için M. Uçmak için iki kez Boşluk, blokların içinden geçmek için N.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Olgun
world_map-3d-grown = %{ $n } büyümüş
world_map-3d-power = Sinyal: 15 üzerinden { $n }
world_map-3d-honey = Bal: { $n } / { $all }
world_map-3d-zoom = Yakından bak (C basılı, tekerlekle artır)
world_map-3d-gate-none = Bu geçidin götürdüğü yere henüz kimse gitmedi: { $place }.
world_map-3d-gate-click = Geçitten geçmek için tıkla
world_map-3d-gate-right = Geçitten geçmek için içine uç ya da sağ tıkla
world_map-3d-live = Dünya oyunda açık: oyun kaydettikçe görünüm güncellenir.
    .server = Sunucu çalışıyor: sunucu dünyayı kaydettikçe görünüm güncellenir.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } burada yeniden doğar
world_map-3d-respawn-someone = Birinin yeniden doğma noktası (oyuncunun adı bilinmiyor)
world_map-3d-loot = Henüz kimse açmadı: açıldığında oyun ganimeti koyar.
world_map-3d-empty-inside = İçi boş
world_map-3d-more = …ve { $n } tane daha
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } yığın, { $faces } yüz, { $pictures } doku, ekran kartında { $size }, { $ms } ms'de hazırlandı

world_map-3d-trader-right = Teklifleri görmek için sağ tıkla
