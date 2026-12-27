# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Dünya okunuyor…
world-reading-n = Dünya okunuyor: { $done } / { $all }
world-head-land = Dünyanın arazisi { $size } yer kaplıyor
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Sunucunun dünyası, yalnızca görüntüleme. Arazisi { $size } yer kaplıyor
world-open-folder = Dünya klasörünü aç
world-tab-map = Harita
# The tab's tip in a server's world.
world-map-about = Dünyanın haritası, yukarıdan ve 3D olarak: yapılar, oyuncular, yatakları ve doğma noktası.
world-tab-advancements = Gelişimler
world-advancements-about = Bu dünyada şimdiye kadar neler başarıldı, geriye ne kaldı: hem oyunun kendisinde hem modlarda, her oyuncu için.
world-tab-trim = Budama
world-tab-copies = Kopyalar
world-copies-about = Bir kopyadan dünya eski hâline döndürülebilir. Oyunun kendisinde ya da yedekleme modlarıyla yapılan kopyalar da burada görünür.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Dünya
world-dim-nether = Nether
world-dim-end = End

## The map's side: colours and height
world-legend-today = bugün

## Players and marks
world-player-unknown = Adı olmayan oyuncu
world-mark-player = { $name }
world-mark-respawn = Yatak ya da diriltici: { $name }
world-mark-death = Son ölüm: { $name }
world-mark-spawn = Dünyanın doğma noktası
world-mark-waypoint = “{ $name }” yer işareti
world-mark-xaero-death = Xaero yer işareti: ölüm yeri

## What does not appear in a world by itself
world-finds = Değerli olanlar
    .text = Bir dünyada asla kendiliğinden çıkmayan şeyler. Oyunun yapılara kendisi koyduğu sandıklar ve bloklar sayılmaz: yeniden çıkarlar. Budama bu yerlere dokunmaz.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = fener
    .line = Fener
world-find-diamond = elmas bloğu
    .line = Elmas bloğu
world-find-netherite = netherit bloğu
    .line = Netherit bloğu
world-find-shulker = shulker kutusu
    .line = Shulker kutusu
world-find-items = içinde eşya olan sandık ya da fıçı
    .line = İçinde eşya olan sandık ya da fıçı
world-find-portal = Nether geçidi
    .line = Nether geçidi
world-find-opened = açılmış sandık ya da fıçı
    .line = Açılmış sandık ya da fıçı

## Under the pointer
world-here-nobody = Burada hiç oyuncu olmadı
world-here-time = Oyuncular burada { $time } kaldı
world-here-unreadable = Bu yığın okunamadı: ona dokunulmuyor
world-here-saved = En son: { $when }
world-here-size = Yığın { $size } yer kaplıyor
world-here-size-big = Yığın 1 MB'tan fazla yer kaplıyor: kendi .mcc dosyasında duruyor
world-here-edge = Bitmemiş bir yığın: oyun yalnızca yapmaya başladı
world-minutes = { $n } dk
world-hours = { $n } sa

## Structures
world-structure = { $kind ->
        [village] Köy
        [mineshaft] Maden ocağı
        [stronghold] Kale
        [fortress] Nether kalesi
        [bastion] Burç kalıntısı
        [end_city] End şehri
        [mansion] Orman malikânesi
        [monument] Okyanus anıtı
        [temple] Tapınak
        [hut] Cadı kulübesi
        [igloo] İglo
        [shipwreck] Gemi enkazı
        [ruins] Okyanus yıkıntıları
        [trail_ruins] Patika harabeleri
        [outpost] Yağmacı karakolu
        [ancient_city] Antik kent
        [trial_chambers] Sınama zindanları
        [portal] Yıkık geçit
        [treasure] Gömülü hazine
        [fossil] Nether fosili
        [camp] Terkedilmiş kamp
       *[other] Yapı
    }
world-structure-mod = { $name } ({ $mod_name })
