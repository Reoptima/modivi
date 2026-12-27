# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Wo Monster erscheinen können
    .tip = Orte, an denen das Spiel ein Monster erscheinen lassen kann: passender Boden, zwei Blöcke Höhe und dunkel. Das Licht ist wie beim letzten Speichern der Welt.
spawn_view-always = Immer: Dort ist es auch am Tag dunkel
spawn_view-night = Nur nachts und bei Gewitter
    .tip = An der Oberfläche ist das fast das ganze Land. Nimm das Häkchen weg, dann bleiben Höhlen und dunkle Ecken.
spawn_view-nether = Hier passt ein Monster hin
spawn_view-end = Hier kann ein Enderman erscheinen
spawn_view-nether-words = Im Nether stört Licht kaum. Zombifizierte Piglins, Ghasts, Magmawürfel, Piglins und Hoglins erscheinen auch neben Lava und Fackeln. Skelette, Wither-Skelette und Endermen nur dort, wo das Blocklicht höchstens 7 ist.
spawn_view-unknown-dim = Die Regeln dieser Dimension kennt Modivi nicht: gezeigt wie in der Oberwelt.
spawn_view-peaceful = In dieser Welt erscheinen jetzt keine Monster: Schwierigkeit Friedlich. Markiert ist, wo sie erscheinen würden.
spawn_view-off = In dieser Welt erscheinen jetzt keine Monster: So steht es in den Spielregeln. Markiert ist, wo sie erscheinen würden.
spawn_view-old = Eine Welt aus einer alten Spielversion: Dort erschienen Monster auch bei schwachem Blocklicht bis 7.
spawn_view-saved-minutes = { $n ->
        [0] Licht wie beim Speichern der Welt gerade eben
        [one] Licht wie beim Speichern der Welt vor { $n } Minute
       *[other] Licht wie beim Speichern der Welt vor { $n } Minuten
    }
spawn_view-saved-hours = { $n ->
        [one] Licht wie beim Speichern der Welt vor { $n } Stunde
       *[other] Licht wie beim Speichern der Welt vor { $n } Stunden
    }
spawn_view-saved-days = { $n ->
        [one] Licht wie beim Speichern der Welt vor { $n } Tag
       *[other] Licht wie beim Speichern der Welt vor { $n } Tagen
    }
spawn_view-game-open = Das Spiel ist offen: Es speichert die Welt alle 5 Minuten.
    .server = Der Server läuft: Er speichert die Welt alle 5 Minuten.
spawn_view-unlit = { $n ->
        [one] In { $n } [Chunk](term-chunk) ist das Licht nicht berechnet: Dort ist nichts markiert. Das Spiel berechnet es, wenn jemand in die Nähe kommt.
       *[other] In { $n } [Chunks](term-chunk) ist das Licht nicht berechnet: Dort ist nichts markiert. Das Spiel berechnet es, wenn jemand in die Nähe kommt.
    }
spawn_view-why = [Warum ist hier nichts markiert](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Monster: immer
spawn_view-here-night = Monster: nur nachts
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Zoome näher an die Karte heran, um die Ebene zu sehen.
spawn_view-fair-cut = Bei Fair Play ist die Ebene nur ohne Schnitt zu sehen: Ein Schnitt würde Höhlen zeigen, in denen noch kein Spieler war.
