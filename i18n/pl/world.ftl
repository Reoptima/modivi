# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Czytam świat…
world-reading-n = Czytam świat: { $done } z { $all }
world-head-land = Teren świata zajmuje { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Świat serwera, tylko do oglądania. Jego teren zajmuje { $size }
world-open-folder = Otwórz folder świata
world-tab-map = Mapa
# The tab's tip in a server's world.
world-map-about = Mapa świata z góry i w 3D: budowle, gracze, ich łóżka i punkt odrodzenia.
world-tab-advancements = Postępy
world-advancements-about = Co już osiągnięto w tym świecie i co zostało: w samej grze i w modach, dla każdego gracza.
world-tab-trim = Przycinanie
world-tab-copies = Kopie
world-copies-about = Z kopii można przywrócić świat takim, jaki był. Widać tu też kopie zrobione w samej grze albo przez mody do kopii zapasowych.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Nadziemie
world-dim-nether = Nether
world-dim-end = End

## The map's side: colours and height
world-legend-today = dziś

## Players and marks
world-player-unknown = Gracz bez nazwy
world-mark-player = { $name }
world-mark-respawn = Łóżko lub kotwica odrodzenia: { $name }
world-mark-death = Ostatnia śmierć: { $name }
world-mark-spawn = Punkt odrodzenia świata
world-mark-waypoint = Znacznik „{ $name }”
world-mark-xaero-death = Znacznik Xaero: miejsce śmierci

## What does not appear in a world by itself
world-finds = Cenne
    .text = Rzeczy, które nigdy nie pojawiają się w świecie same. Skrzynie i bloki, które gra sama stawia w strukturach, się nie liczą: pojawią się znowu. Przycinanie nie rusza takich miejsc.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = magiczna latarnia
    .line = Magiczna latarnia
world-find-diamond = blok diamentu
    .line = Blok diamentu
world-find-netherite = blok netherytu
    .line = Blok netherytu
world-find-shulker = shulkerowa skrzynia
    .line = Shulkerowa skrzynia
world-find-items = skrzynia lub beczka z rzeczami w środku
    .line = Skrzynia lub beczka z rzeczami w środku
world-find-portal = netherowy portal
    .line = Netherowy portal
world-find-opened = otwarta skrzynia lub beczka
    .line = Otwarta skrzynia lub beczka

## Under the pointer
world-here-nobody = Nie było tu graczy
world-here-time = Gracze byli tu { $time }
world-here-unreadable = Tego chunku nie udało się odczytać: nie ruszamy go
world-here-saved = Ostatnio: { $when }
world-here-size = Chunk zajmuje { $size }
world-here-size-big = Chunk zajmuje ponad 1 MB: leży we własnym pliku .mcc
world-here-edge = Niedokończony chunk: gra dopiero zaczęła go tworzyć
world-minutes = { $n } min
world-hours = { $n } godz.

## Structures
world-structure = { $kind ->
        [village] Wioska
        [mineshaft] Opuszczona kopalnia
        [stronghold] Twierdza
        [fortress] Forteca Netheru
        [bastion] Pozostałości bastionu
        [end_city] Miasto Endu
        [mansion] Leśny dwór
        [monument] Podwodna świątynia
        [temple] Świątynia
        [hut] Chatka wiedźmy
        [igloo] Igloo
        [shipwreck] Wrak statku
        [ruins] Podwodne ruiny
        [trail_ruins] Ruiny szlaku
        [outpost] Posterunek grabieżców
        [ancient_city] Pradawne miasto
        [trial_chambers] Komnaty prób
        [portal] Ruina portalu
        [treasure] Ukryty skarb
        [fossil] Netherowa skamielina
        [camp] Opuszczone obozowisko
       *[other] Budowla
    }
world-structure-mod = { $name } ({ $mod_name })
