# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Welt wird gelesen …
world-reading-n = Welt wird gelesen: { $done } von { $all }
world-head-land = Das Land der Welt belegt { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Welt eines Servers, nur zum Ansehen. Ihr Land belegt { $size }
world-open-folder = Weltordner öffnen
world-tab-map = Karte
# The tab's tip in a server's world.
world-map-about = Die Karte der Welt von oben und in 3D: Bauwerke, Spieler, ihre Betten und der Einstiegspunkt.
world-tab-advancements = Fortschritte
world-advancements-about = Was in dieser Welt schon erreicht ist und was noch fehlt: im Spiel selbst und in den Mods, für jeden Spieler.
world-tab-trim = Zuschneiden
world-tab-copies = Kopien
world-copies-about = Aus einer Kopie lässt sich die Welt so zurückholen, wie sie war. Hier stehen auch Kopien, die im Spiel selbst oder von Backup-Mods gemacht wurden.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Oberwelt
world-dim-nether = Nether
world-dim-end = Das Ende

## The map's side: colours and height
world-legend-today = heute

## Players and marks
world-player-unknown = Spieler ohne Namen
world-mark-player = { $name }
world-mark-respawn = Bett oder Seelenanker: { $name }
world-mark-death = Letzter Tod: { $name }
world-mark-spawn = Einstiegspunkt der Welt
world-mark-waypoint = Wegpunkt „{ $name }“
world-mark-xaero-death = Wegpunkt von Xaero: Todesort

## What does not appear in a world by itself
world-finds = Wertvolles
    .text = Dinge, die nie von selbst in einer Welt entstehen. Truhen und Blöcke, die das Spiel selbst in Bauwerke setzt, zählen nicht: Sie kommen wieder. Das Zuschneiden lässt solche Orte in Ruhe.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = Leuchtfeuer
    .line = Leuchtfeuer
world-find-diamond = Diamantblock
    .line = Diamantblock
world-find-netherite = Netheritblock
    .line = Netheritblock
world-find-shulker = Shulker-Kiste
    .line = Shulker-Kiste
world-find-items = Truhe oder Fass mit Sachen darin
    .line = Truhe oder Fass mit Sachen darin
world-find-portal = Netherportal
    .line = Netherportal
world-find-opened = geöffnete Truhe oder Fass
    .line = Geöffnete Truhe oder Fass

## Under the pointer
world-here-nobody = Hier waren keine Spieler
world-here-time = Spieler waren hier { $time }
world-here-unreadable = Dieser Chunk ließ sich nicht lesen: Er bleibt, wie er ist
world-here-saved = Zuletzt hier: { $when }
world-here-size = Der Chunk braucht { $size }
world-here-size-big = Der Chunk braucht mehr als 1 MB: Er liegt in einer eigenen .mcc-Datei
world-here-edge = Ein unfertiger Chunk: Das Spiel hat ihn nur angefangen
world-minutes = { $n } Min.
world-hours = { $n } Std.

## Structures
world-structure = { $kind ->
        [village] Dorf
        [mineshaft] Mine
        [stronghold] Festung
        [fortress] Netherfestung
        [bastion] Bastionsruine
        [end_city] Endsiedlung
        [mansion] Waldanwesen
        [monument] Ozeanmonument
        [temple] Tempel
        [hut] Sumpfhütte
        [igloo] Iglu
        [shipwreck] Schiffswrack
        [ruins] Ozeanruinen
        [trail_ruins] Pfadruinen
        [outpost] Plünderer-Außenposten
        [ancient_city] Antike Stätte
        [trial_chambers] Prüfungskammern
        [portal] Portalruine
        [treasure] Vergrabener Schatz
        [fossil] Netherfossil
        [camp] Verlassenes Lager
       *[other] Bauwerk
    }
world-structure-mod = { $name } ({ $mod_name })
