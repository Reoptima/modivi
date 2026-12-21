# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Diese Welt hat noch kein Land: Es wurde noch nicht darin gespielt.

## Players and marks
world_side-players = Spieler
world_side-player-seen = Zuletzt im Spiel { $when }
world_side-more = Mehr
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Auf der Karte zeigen
world_side-player-things = Sachen
    .tip = Was der Spieler trägt, dabeihat und in der Endertruhe hat
world_side-player-less = Weniger
world_side-player-mode = { $mode ->
        [0] Überlebensmodus
        [1] Kreativmodus
        [2] Abenteuermodus
        [3] Zuschauermodus
       *[other] Spielmodus unbekannt
    }
world_side-player-played = In dieser Welt: { $time }
world_side-player-went = Strecke: { $km } km zu Fuß, schwimmend, reitend und fliegend
world_side-player-mined = Abgebaute Blöcke: { $n }, davon Diamanterz: { $diamonds }
world_side-player-fights = Besiegte Mobs: { $kills }, Tode: { $deaths }
world_side-player-level = Erfahrungslevel: { $n }
world_side-marks = Markierungen

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Spuren von Spielern
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Geöffnete Truhen: { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
    .text = Truhen und Fässer, die jemand geöffnet hat. Nichts Wertvolles, aber ein Zeichen, dass hier Spieler waren: Das Spiel stellt Truhen geschlossen hin. Das Zuschneiden lässt sie stehen, solange „Geöffnete Truhen behalten“ angehakt ist.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Blöcke von { $x0 }, { $z0 } bis { $x1 }, { $z1 }
world_side-chunk-none = Hier ist kein Chunk: Das Spiel hat ihn noch nicht erzeugt
world_side-chunk-later = Dieser Ort wird noch gelesen
world_side-chunk-spawners = Spawner: { $n }
world_side-chunk-opened = Geöffnete Truhe oder Fass – eine Spur von Spielern
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Karte einfärben: „{ $colors }“
world_side-chunk-copy = Koordinaten kopieren
    .short = Kopieren
    .tip = Die Koordinaten der Mitte dieses Chunks: x und z. Überall einfügbar ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Kopiert: { $x } { $z }

## Structures
world_side-structures = Bauwerke

world_side-traders-chips = Beruf wählen: Seine Händler erscheinen in der Liste und auf der Karte
