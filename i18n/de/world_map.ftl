# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Zieh die Karte mit der Maus, das Mausrad holt sie näher oder weiter weg. Klick auf eine Stelle, um zu sehen, was dort ist.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] Block
       *[other] Blöcke
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Ebenen
    .tip = Die Farben der Karte und was darauf zu sehen ist
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Fair Play
    .on = Die Karte wie im Überlebensmodus: das Land, das Spieler sehen konnten, und die Bauwerke, denen sie nahe kamen. Der Rest liegt im Nebel; nichts Unterirdisches, keine Spawner, einen Schnitt nur im Nether. Klick, um alles zu zeigen.
    .off = Die Karte wie im Überlebensmodus zeigen: Nebel, wo Spieler nicht hinsehen konnten, ohne Unterirdisches, Spawner und Bauwerke, denen sie nie nahe kamen.
# Under the pointer, over land in fair play's fog.
world_map-fog = Im Nebel: so weit haben Spieler nie gesehen
world_map-bare-back = Alles wieder auf der Karte zeigen (F1 oder Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Knöpfe zum Bewegen
    .tip = Pfeile, Drehen, hoch und runter, näher und weiter als Knöpfe, für alle, denen Maus oder Tasten schwerfallen. Maus und Tasten gehen auch ohne sie.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Hinweis
    .tip = Den Hinweis unten zeigen oder ausblenden
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listen
    .tip = Spieler, Markierungen, Bauwerke, Wertvolles und Spuren von Spielern
# For a screen reader: the map's name, and what is said after it.
world_map-map = Weltkarte
    .tip = Die Pfeiltasten verschieben die Karte, Plus und Minus zoomen hinein und heraus, Pos1 springt zum Spieler, M öffnet die 3D-Ansicht. Alles auf der Karte steht auch in „{ world_map-lists }“.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = In dieser Welt ist kein Land gespeichert – die Karte hat nichts zu zeigen.
    .old = Das Land dieser Welt ist im Format sehr alter Spielversionen (vor 1.2) gespeichert – das kann Modivi nicht zeichnen.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Zum Spieler (Pos1)
    .none = In dieser Dimension sind keine Spieler
world_map-whole = Die ganze Welt
world_map-nearer = Näher (+)
world_map-farther = Weiter weg (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Karte nach links schieben (Pfeil nach links)
world_map-up = Karte nach oben schieben (Pfeil nach oben)
world_map-down = Karte nach unten schieben (Pfeil nach unten)
world_map-right = Karte nach rechts schieben (Pfeil nach rechts)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Höhe
world_map-height-top = Oberfläche
    .tip = Das Land von oben, wie vom Himmel aus gesehen.
world_map-height-whole = Ganz
    .tip = Der ganze Nether, ohne Schnitt.
world_map-height-slice = Schnitt
    .tip = Zeigt, was unter dieser Höhe liegt – wie die Minikarte von Xaero in Höhlen.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D-Ansicht (M): das Gebiet um den gewählten Chunk (Probe)
    .back = Zurück zur Karte (M oder Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Teil der Welt in 3D
    .tip = Pfeile und W A S D verschieben, Q und E drehen, R und F neigen, Plus und Minus holen es näher oder weiter weg, C zoomt heran, M oder Esc führt zurück zur Karte.
# Along the view's bottom.
world_map-3d-hint = Mit der Maus ziehen zum Verschieben, mit der rechten Taste zum Drehen; das Mausrad holt es näher oder weiter weg. C zoomt heran, M führt zurück zur Karte.
world_map-3d-making = Baue das Gebiet …
world_map-3d-empty = Hier ist kein gespeichertes Land – nichts zu zeigen.
world_map-3d-unsupported = Die Grafikkarte dieses Computers kann die 3D-Ansicht nicht zeigen.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Ein Gebiet von { $n } × { $n } { $n ->
            [one] Chunk
           *[other] Chunks
        } zeigen
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Nach links drehen (Q)
world_map-3d-right = Nach rechts drehen (E)
world_map-3d-up = Von oben ansehen (R)
world_map-3d-down = Von der Seite ansehen (F)
world_map-3d-move-left = Nach links verschieben (Pfeil nach links oder A)
world_map-3d-move-ahead = Nach vorn verschieben (Pfeil nach oben oder W)
world_map-3d-move-back = Nach hinten verschieben (Pfeil nach unten oder S)
world_map-3d-move-right = Nach rechts verschieben (Pfeil nach rechts oder D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Sichtweite
    .tip = Das Land ringsum ist etwa { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } in jede Richtung zu sehen. Je näher, desto leichter für die Grafikkarte.
world_map-3d-reach-near = Nah
world_map-3d-reach-middle = Mittel
world_map-3d-reach-far = Weit
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Umkreisen
    .tip = Die Kamera kreist um den Punkt, auf den sie schaut
world_map-3d-fly = Fliegen
    .tip = Selbst fliegen, wie ein Zuschauer im Spiel: W A S D, Leertaste nach oben, Umschalt nach unten
# A tick while flying: off, one walks.
world_map-3d-through = Durch Blöcke
    .tip = Häkchen weg (oder N): fliegen wie im Kreativmodus. Wände halten dich auf, zweimal Leertaste zum Landen oder Abheben.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D-Ansicht
    .tip = Himmel und Tageszeit, schöne Grafik, was gezeigt wird und die Qualität.
world_map-3d-sky = Himmel
world_map-3d-show = Anzeigen
world_map-3d-quality = Qualität
world_map-3d-own = Eigene
world_map-3d-parts = Gebiet und Sichtweite
world_map-3d-light-fancy = Mit schöner Grafik ist das Licht immer an.
world_map-3d-hour-strip = Zieh die Sonne: die Tageszeit. Die Pfeiltasten gehen eine Viertelstunde weiter.
world_map-3d-saving = Sparsam
    .tip = Weniger Speicher und Arbeit für die Grafikkarte: ein Gebiet von 8 × 8, nur das nahe Land.
world_map-3d-usual = Normal
    .tip = Ein Gebiet von 16 × 16, das ganze ferne Land, der nahe Teil davon aus Blöcken.
world_map-3d-full = Voll
    .tip = Wie „Normal“, und das Land aus Blöcken ist viel weiter zu sehen.
world_map-3d-size = Gebiet
world_map-3d-fine = Land in der Ferne
    .tip = Echte Blöcke mit Texturen und Bäumen bis { $n } Blöcke ringsum (0: nur Farbe und Höhe)
world_map-3d-fine-plain = Einfach
world_map-3d-fine-blocks = Aus Blöcken
world_map-3d-fine-all = Aus Blöcken, weiter
world_map-3d-things = Kreaturen und Gegenstände
    .tip = Tiere, Monster, Dorfbewohner, Ständer, Rahmen, Gemälde und Dinge am Boden – dort, wo das Spiel sie gespeichert hat.
world_map-3d-roof = Dach des Nethers
    .tip = Die Schicht aus Grundgestein über dem ganzen Nether und alles, was darauf liegt. Ohne das Dach siehst du von oben die Höhlen darunter.
world_map-3d-thing-baby = Jungtier
world_map-3d-thing-tame = Gezähmt
world_map-3d-thing-health = Gesundheit: { $n }
world_map-3d-thing-wears = Trägt: { $list }
world_map-3d-thing-inside = Darin: { $list }
world_map-3d-hour = Tageszeit
    .tip = Nur in dieser Ansicht: In der Welt selbst ändert sich nichts.
world_map-3d-hour-plain = Immer hell
world_map-3d-hour-world = Wie in der Welt
world_map-3d-hour-dawn = Sonnenaufgang
world_map-3d-hour-noon = Tag
world_map-3d-hour-dusk = Sonnenuntergang
world_map-3d-hour-night = Nacht
world_map-3d-fancy = Schöne Grafik
    .tip = Schatten der Sonne, weiches Licht, Wellen und Spiegelungen, Wolken, Wetter. Die Grafikkarte arbeitet viel mehr und Modivi braucht mehr Speicher.
world_map-3d-fancy-none = Die Grafikkarte dieses Computers kann die schöne Grafik nicht anzeigen.
world_map-3d-weather-clear = Klar
world_map-3d-weather-cloudy = Bewölkt
world_map-3d-weather-rain = Regen
world_map-3d-weather-snow = Schnee
world_map-3d-shoot = Bild der Ansicht ohne Knöpfe – in „Downloads“ (F2)
world_map-3d-light = Licht wie im Spiel
    .tip = Fackeln, Lava und Fenster leuchten, wie es in der Welt gespeichert ist. Ganz dunkel werden Höhlen nie.
world_map-3d-moving = Wasser, Feuer, Laub und Gras bewegen sich
    .tip = Solange das an ist, arbeitet die Grafikkarte ständig.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Klick zeigt den Inhalt
world_map-3d-chest-right = Rechtsklick zeigt den Inhalt
world_map-3d-chest-player-click = Klick zeigt, was dabei ist
world_map-3d-chest-player-right = Rechtsklick zeigt, was dabei ist
world_map-3d-chest-none = Hier gibt es nichts zu öffnen.
world_map-3d-chest-player = Spieler
world_map-3d-chest-worn = Getragen
world_map-3d-chest-hand = Zweithand
world_map-3d-chest-carried = Inventar
world_map-3d-chest-ender = Endertruhe
world_map-3d-chest-ender-of = Endertruhe: { $who }
world_map-3d-chest-more = Hände und der Rest
world_map-3d-chest-taken = { $n } von { $all } belegt
world_map-3d-chest-hint = Kleine Kästchen in der Ecke: Da ist etwas drin. Klicke, um es zu öffnen; Esc führt zurück.
world_map-3d-chest-free = { $name }: leer
world_map-3d-chest-look = { $name } (nur fürs Aussehen)
world_map-3d-chest-place = { $place ->
    [head] Kopf
    [chest] Körper
    [legs] Beine
    [feet] Füße
   *[hand] Zweithand
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Haltbarkeit: { $left } von { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] Block
       *[other] Blöcke
    }
world_map-3d-north = Nach Norden drehen
world_map-3d-surface = An die Oberfläche
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, Blick nach { $way ->
        [north] Norden
        [east] Osten
        [south] Süden
       *[west] Westen
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, Blick nach { $way ->
        [north] Norden
        [east] Osten
        [south] Süden
       *[west] Westen
    }, { $speed } { $speed ->
        [one] Block
       *[other] Blöcke
    } pro Sekunde
# Buttons while flying.
world_map-3d-rise = Höher (Leertaste)
world_map-3d-sink = Tiefer (Umschalt)
world_map-3d-faster = Schneller (Plus oder Mausrad)
world_map-3d-slower = Langsamer (Minus oder Mausrad)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Klick in die Ansicht, dann schaut die Maus umher, Esc lässt sie los. W A S D zum Fliegen, Leertaste und Umschalt nach oben und unten, Strg schneller, das Mausrad stellt die Geschwindigkeit ein, C zoomt heran, M führt zurück zur Karte. { $mode ->
        [through] N zum Fliegen zwischen Blöcken, wie im Kreativmodus.
       *[soars] Zweimal Leertaste zum Laufen, N für durch Blöcke.
    }
world_map-3d-walk-hint = Klick in die Ansicht, dann schaut die Maus umher, Esc lässt sie los. W A S D zum Laufen, Leertaste zum Springen, Strg zum Rennen, Umschalt zum Schleichen, C zum Heranzoomen, M zurück zur Karte. Zweimal Leertaste zum Fliegen, N für durch Blöcke.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Ausgewachsen
world_map-3d-grown = Zu { $n } % gewachsen
world_map-3d-power = Signal: { $n } von 15
world_map-3d-honey = Honig: { $n } von { $all }
world_map-3d-zoom = Näher hinsehen (C halten, Mausrad – stärker)
world_map-3d-gate-none = Dort, wohin dieses Portal führt, war noch niemand: { $place }.
world_map-3d-gate-click = Klicke, um durch das Portal zu gehen
world_map-3d-gate-right = Flieg hinein oder klicke rechts, um durch das Portal zu gehen
world_map-3d-live = Die Welt ist im Spiel geöffnet: Die Ansicht aktualisiert sich, wenn das Spiel speichert.
    .server = Der Server läuft: Die Ansicht aktualisiert sich, wenn er die Welt speichert.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = Hier erscheint { $who } wieder
world_map-3d-respawn-someone = Hier ist jemandes Wiedereinstiegspunkt (der Name ist unbekannt)
world_map-3d-loot = Noch nie geöffnet: Das Spiel legt die Beute hinein, wenn man sie öffnet.
world_map-3d-empty-inside = Innen leer
world_map-3d-more = …und { $n } weitere
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] Chunk
       *[other] Chunks
    }, { $faces } { $faces ->
        [one] Fläche
       *[other] Flächen
    }, { $pictures } { $pictures ->
        [one] Textur
       *[other] Texturen
    }, { $size } auf der Grafikkarte, gebaut in { $ms } ms

world_map-3d-trader-right = Rechtsklick zeigt die Angebote
