# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portale
    .tip = Portale in den Nether und zurück. Die Zahl rechts sagt, wie viele es gibt. Klick auf ein Portal auf der Karte, um zu sehen, wohin es führt.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portal in den Nether
        [overworld] Portal in die Oberwelt
       *[other] Netherportal
    }
world_portal-looking = Ich schaue, wohin das Portal führt …
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Gegenstück im Nether: bei x { $x }, z { $z }
       *[overworld] Gegenstück in der Oberwelt: bei x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Dort gibt es schon ein Portal: x { $x }, z { $z }. Das Spiel bringt dich dorthin
world_portal-none = In der Nähe gibt es kein Portal: Das Spiel baut ein neues
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Im Nether war noch niemand. Wenn du in dieses Portal gehst, baut das Spiel das Gegenstück bei x { $x }, z { $z }
       *[overworld] In der Oberwelt war noch niemand. Wenn du in dieses Portal gehst, baut das Spiel das Gegenstück bei x { $x }, z { $z }
    }
world_portal-show = Zeigen
    .tip = { $to ->
        [nether] Den Nether an dieser Stelle öffnen
       *[overworld] Die Oberwelt an dieser Stelle öffnen
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] Im Nether liegt diese Stelle bei x { $x }, z { $z }
       *[overworld] In der Oberwelt liegt diese Stelle bei x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Hierher führt ein Portal aus der Oberwelt
       *[nether] Hierher führt ein Portal aus dem Nether
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Hier sucht das Spiel ein Portal: { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } in jede Richtung
world_portal-taken = Das Spiel bringt dich zu diesem Portal

## More of a portal in a chunk's card
world_portal-gone = Hier ist kein Portal mehr: Es wurde abgebaut, nachdem Modivi die Karte gelesen hat.
world_portal-one = Portal bei x { $x }, y { $y }, z { $z }
world_portal-unseen = Das Spiel sieht dieses Portal nicht: In den Einträgen der Welt fehlt es. Das passiert, wenn Programme die Welt bearbeitet haben. Lösch es und entzünde es neu, dann sieht das Spiel es.
world_portal-either = Dort sind zwei Portale gleich nah: Das Spiel nimmt eines von beiden
world_portal-depends = Das hängt davon ab, wo du im Portal stehst:
world_portal-way = { $end ->
        [west] am Westrand:
        [east] am Ostrand:
        [north] am Nordrand:
        [south] am Südrand:
       *[some] in einem Teil:
    } { $what ->
        [place] zum Portal am Ort
        [own] zu deinem neuen Portal
        [portal] zum Portal bei x { $x }, y { $y }, z { $z }
        [either] zu einem von zwei gleich nahen Portalen bei x { $x }, y { $y }, z { $z }
       *[new] das Spiel baut ein neues bei x { $x }, z { $z }
    }
world_portal-mine = Wird abgebaut
world_portal-mine-place = Dein Portal
world_portal-mine-new = Dein neues Portal

## «Где строить портал», the planner
world_portal-plan = Wo ein Portal bauen
    .tip = Zeigt, wo du ein Portal bauen musst, damit es hin und zurück führt, als ein Paar
world_portal-plan-off = Netherportale führen nur zwischen Oberwelt und Nether: Das Ende und die Dimensionen von Mods berechnet Modivi nicht
world_portal-done = Fertig
    .tip = „{ world_portal-plan }“ schließen (Esc)
world_portal-at = { $side ->
        [nether] Portal im Nether
       *[overworld] Portal in der Oberwelt
    }
world_portal-field = { $of ->
        [own] Dein neues Portal, { $k }
       *[place] Ort, { $k }
    }
world_portal-field-y = Die Höhe deiner Füße im Portal (die unterste Reihe der Öffnung), wie Y auf dem F3-Bildschirm
world_portal-copy = Kopieren
world_portal-copied = Kopiert
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Oder wähl ein Portal
world_portal-pick-row = x { $x }, z { $z }: { $n } { $n ->
        [one] Block
       *[other] Blöcke
    }
world_portal-ready = Fertiges Portal { $w } × { $h }, entlang { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Vom Spieler: { $nether } { $nether ->
                [one] Block
               *[other] Blöcke
            } durch den Nether; in der Oberwelt sind das { $walk }
           *[spawn] Vom Einstiegspunkt: { $nether } { $nether ->
                [one] Block
               *[other] Blöcke
            } durch den Nether; in der Oberwelt sind das { $walk }
        }
       *[overworld] { $from ->
            [player] Vom Spieler: { $walk } { $walk ->
                [one] Block
               *[other] Blöcke
            } zu Fuß oder etwa { $nether } durch den Nether
           *[spawn] Vom Einstiegspunkt: { $walk } { $walk ->
                [one] Block
               *[other] Blöcke
            } zu Fuß oder etwa { $nether } durch den Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] Im Nether
       *[overworld] In der Oberwelt
    }
world_portal-build = Bau das Portal hier: x { $x }, y { $y }, z { $z }
world_portal-square = [Wo das Spiel sucht](term-portal-search): ein Quadrat von { $n } × { $n } um diesen Punkt, in jeder Höhe
world_portal-empty = Hier gibt es keine Portale: Das Spiel baut ein neues neben dem Punkt
world_portal-row = Portal bei x { $x }, y { $y }, z { $z }: { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } { $to ->
        [place] bis zum Ort
       *[point] bis zum Punkt
    }{ $taken ->
        [yes] , das Spiel nimmt es
       *[no] {""}
    }
world_portal-break = Baue ich ab
    .tip = Rechnet so, als gäbe es dieses Portal nicht, und sagt, wie du es entfernst
world_portal-own = Baue hier mein eigenes
    .tip = Fügt dem Plan ein neues Portal 2 × 3 in einem Rahmen 4 × 5 an diesem Punkt hinzu. Verschieb es mit den Feldern oder mit „{ world_portal-own-elsewhere }“.
world_portal-along = Entlang { $axis }
world_portal-floor-fair = Dort war noch niemand: Im fairen Spiel zeigt Modivi nicht, welcher Boden dort ist
world_portal-floor-here = Steht auf dem Boden: Y { $y }
world_portal-floor = Boden in der Nähe: Y { $y }, { $n } { $way ->
        [higher] höher
       *[lower] tiefer
    } als der Punkt
world_portal-floor-set = Auf den Boden stellen
world_portal-floor-none = Kein Boden nahe am Punkt
world_portal-lava = Unter diesem Ort ist Lava
world_portal-show-there = { $side ->
        [nether] Im Nether zeigen
       *[overworld] In der Oberwelt zeigen
    }
world_portal-show-place = Ort zeigen
world_portal-failed = Die Welt ließ sich nicht lesen: Ich versuche es noch einmal
world_portal-to-there = Hin: { $what ->
        [place] zum Portal am Ort
        [own] zu deinem neuen Portal
        [portal] zum Portal bei x { $x }, y { $y }, z { $z }
        [either] zu einem von zwei gleich nahen Portalen bei x { $x }, y { $y }, z { $z }
       *[new] das Spiel baut ein neues bei x { $x }, z { $z }
    }
world_portal-to-there-depends = Hin: Das hängt davon ab, wo du im Portal stehst
world_portal-back-from = Aus dem Portal bei x { $x }, y { $y }, z { $z }:
world_portal-back = Zurück: { $what ->
        [place] genau hierher, das Paar passt
        [own] zu deinem neuen Portal: ein [Portal in eine Richtung](term-portal-one-way)
        [portal] zum Portal bei x { $x }, y { $y }, z { $z }: ein [Portal in eine Richtung](term-portal-one-way)
        [either] zu einem von zwei gleich nahen Portalen bei x { $x }, y { $y }, z { $z }: vielleicht ein [Portal in eine Richtung](term-portal-one-way)
       *[new] das Spiel baut ein neues bei x { $x }, z { $z }: ein [Portal in eine Richtung](term-portal-one-way)
    }
world_portal-back-depends = Zurück: Das hängt davon ab, wo du im Portal stehst
world_portal-pair-ok = Das Paar passt
world_portal-fix-build = Damit das Paar passt, bau dein Portal genau bei x { $x }, y { $y }, z { $z }
world_portal-fix-break = Damit das Paar passt, bau das Portal { $side ->
        [nether] im Nether
       *[overworld] in der Oberwelt
    } bei x { $x }, y { $y }, z { $z } ab
world_portal-fix-none = Mit einem Schritt wird kein Paar daraus: Versuch einen anderen Ort oder bau Portale in der Nähe ab
world_portal-changes = Was sich noch ändert:
world_portal-change = { $side ->
        [nether] Das Portal im Nether
       *[overworld] Das Portal in der Oberwelt
    } bei x { $x }, z { $z } führt dann { $will ->
        [place] zum Portal am Ort
        [own] zu deinem neuen Portal
        [portal] zum Portal bei x { $wx }, z { $wz }
        [new] zu einem neuen Portal, das das Spiel baut
       *[some] an verschiedene Orte, je nachdem, wo du stehst
    } und nicht { $was ->
        [place] zum Portal am Ort
        [own] zu deinem neuen Portal
        [portal] zum Portal bei x { $ox }, z { $oz }
        [new] zu einem neuen Portal, das das Spiel bauen würde
       *[some] an verschiedene Orte
    }
world_portal-note = Portal { $side ->
        [nether] im Nether
       *[overworld] in der Oberwelt
    } bei x { $x }, y { $y }, z { $z } abbauen
world_portal-note-way = { $how ->
        [portal] Jetzt führt das Portal bei x { $px }, z { $pz } dorthin
        [here] { $n } { $n ->
            [one] Block
           *[other] Blöcke
        } vom Ort entfernt
       *[near] { $n } { $n ->
            [one] Block
           *[other] Blöcke
        } von dem Punkt entfernt, zu dem dein Portal führt
    }
world_portal-note-take = Nimm Feuerzeug oder Feuerkugel und 10 Obsidian mit. Wenn du das Portal auf der anderen Seite abbaust, gibt es keinen Weg zurück, bis du ein neues entzündest.
world_portal-note-pick = Am schnellsten baut eine Diamantspitzhacke oder Netheritspitzhacke den Rahmen ab — etwa 9 Sekunden pro Block; eine Eisenspitzhacke braucht etwa 40 Sekunden, die bloße Hand etwa 4 Minuten. Bau einen beliebigen Block des Rahmens ab, nur keine Ecke.
world_portal-note-order = Bau und entzünde zuerst dein Portal, dann bau dieses ab: So gibt es immer einen Weg zurück.
world_portal-saved = Alles ist so wie beim letzten Speichern der Welt. Nur Oberwelt und Nether zählen: Das Ende und die Dimensionen von Mods berechnet Modivi nicht.
world_portal-live = Das Spiel ist offen: Es speichert die Welt alle 5 Minuten und im Einzelspieler auch in der Pause (Esc). Ein Portal, das du gerade entzündet oder abgebaut hast, sieht Modivi nach dem Speichern.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Ein Portal
world_portal-mode-road = Weg durch den Nether
    .tip = Zwei Orte in der Oberwelt und der Weg zwischen ihnen durch den Nether: wo die Portale hinkommen, wie weit und in welche Richtung
world_portal-route-end = { $n ->
        [1] Von
       *[other] Nach
    }
world_portal-route-at = { $built ->
        [yes] Portal bei x { $x }, y { $y }, z { $z }
       *[no] neues Portal bei x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Mehr
    .tip = Diesen Ort in „{ world_portal-mode-one }“ öffnen: Portale in der Nähe, „{ world_portal-break }“, der Boden, was du mitnimmst
world_portal-route-of = Ort { $n } des Wegs durch den Nether
world_portal-route-pair = { $how ->
        [ok] Das Paar passt: im Nether bei x { $x }, y { $y }, z { $z }
        [own] Das Paar passt: im Nether dein neues Portal bei x { $x }, y { $y }, z { $z }
        [new] Im Nether gibt es noch kein Portal: das Spiel baut ein neues bis zu 16 Blöcke von x { $x }, y { $y }, z { $z } entfernt. Wo genau, lässt sich vorher nicht sagen
        [cross] Das Paar passt nicht: im Nether führt das Spiel zum Portal von Ort { $other } bei x { $x }, y { $y }, z { $z }
        [cross-back] Das Paar passt nicht: zurück führt das Spiel zu Ort { $other }
        [back] Das Paar passt nicht: zurück führt das Spiel zum Portal bei x { $x }, y { $y }, z { $z }, ein [Portal in eine Richtung](term-portal-one-way)
        [back-new] Das Paar passt nicht: zurück baut das Spiel ein neues Portal bei x { $x }, z { $z }, ein [Portal in eine Richtung](term-portal-one-way)
        [either] Im Nether eines von zwei gleich nahen Portalen bei x { $x }, y { $y }, z { $z }: welches das Spiel nimmt, lässt sich vorher nicht sagen
       *[depends] Wohin das Portal führt, hängt davon ab, wo du darin stehst: siehe „{ world_portal-route-details }“
    }
world_portal-route-passed = { $far ->
        [yes] Dein neues Portal findet das Spiel nicht: es ist mehr als 16 Blöcke vom Punkt x { $x }, z { $z } entfernt
       *[no] Dein neues Portal nimmt das Spiel nicht: das Portal bei x { $x }, y { $y }, z { $z } liegt näher am Punkt
    }
world_portal-route-cross = Die Enden kommen durcheinander: die Quadrate, in denen das Spiel die Portale von Ort 1 und 2 im Nether sucht, überschneiden sich.
world_portal-route-fragile = Die Suchquadrate von Ort 1 und 2 im Nether überschneiden sich. Solange das Portal von Ort { $n } im Nether steht, passen die Paare. Baust du es ab, führt Ort { $n } zum Portal von Ort { $other }.
world_portal-route-edge = { $way ->
        [there] Der Punkt von Ort { $n } im Nether stößt an den Weltrand: das Spiel hält ihn am Rand.
       *[back] Der Rückweg von Ort { $n } stößt an den Weltrand: das Spiel hält den Punkt am Rand, und das Paar passt vielleicht nicht.
    }
world_portal-route-title = Der Weg im Nether
world_portal-route-straight = Geradeaus: { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } nach { $dir ->
        [n] Norden
        [ne] Nordosten
        [e] Osten
        [se] Südosten
        [s] Süden
        [sw] Südwesten
        [w] Westen
       *[nw] Nordwesten
    }
    .tip = Dreh dich so, dass die erste Zahl in der Zeile Facing auf dem F3-Bildschirm etwa { $yaw } ist. Zurück etwa { $back }.
world_portal-route-height = { $way ->
        [up] { $n } hoch
        [down] { $n } runter
       *[flat] Eben
    }: die Portale im Nether liegen auf Höhe { $a } und { $b }
world_portal-route-height-unknown = Die Höhe des Wegs steht fest, sobald die Portale im Nether da sind
world_portal-route-axes = Entlang x und z: { $n } { $n ->
        [one] Block
       *[other] Blöcke
    }: nach { $xdir ->
        [e] Osten
       *[w] Westen
    } bis x { $x }, dann nach { $zdir ->
        [s] Süden
       *[n] Norden
    } bis z { $z }
world_portal-route-compare = Durch den Nether { $k }-mal kürzer: geradeaus durch die Oberwelt sind es { $w } { $w ->
        [one] Block
       *[other] Blöcke
    }
world_portal-route-compare-not = { $way ->
        [little] Durch den Nether nur wenig kürzer
       *[not] Durch den Nether nicht kürzer
    }: geradeaus durch die Oberwelt sind es { $w } { $w ->
        [one] Block
       *[other] Blöcke
    }
world_portal-route-run = Rennend: etwa { $fast } { $fastm ->
        [yes] { $fast ->
            [one] Minute
           *[other] Minuten
        }
       *[no] { $fast ->
            [one] Sekunde
           *[other] Sekunden
        }
    } statt { $slow } { $slowm ->
        [yes] { $slow ->
            [one] Minute
           *[other] Minuten
        }
       *[no] { $slow ->
            [one] Sekunde
           *[other] Sekunden
        }
    }
world_portal-route-both = Damit beide Paare sicher passen, bau deine eigenen Portale im Nether genau an den Punkten.
world_portal-route-build-both = Baue beide
world_portal-route-over = { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } durch die Oberwelt
world_portal-route-overlap = Die Quadrate überschneiden sich
world_portal-route-ok = Beide Paare passen
world_portal-route-bad = Ort { $n }: das Paar passt nicht

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Setz Ort 1: wo du losgehst
           *[other] Setz Ort 2: wohin du gehst
        }
        [point-again] { $n ->
            [1] Versetz Ort 1: wo du losgehst
           *[other] Versetz Ort 2: wohin du gehst
        }
        [place] Setz den Ort des Portals
        [place-again] Versetz den Ort des Portals
        [own] { $side ->
            [nether] Setz dein eigenes Portal im Nether
           *[overworld] Setz dein eigenes Portal in der Oberwelt
        }
       *[point-own] Setz dein eigenes Portal von Ort { $n } im Nether
    }
world_portal-put-how = { $how ->
        [map] Klick auf die Karte oder auf ein Portal.
        [keys] Die Pfeile verschieben die Karte, Enter setzt es auf das Kreuz in der Mitte.
        [square] Klick in das Quadrat: Dort findet es das Spiel.
        [block] Klick auf einen Block.
        [aim] Richte das Kreuz auf einen Block und klick oder drück Enter.
       *[catch] Klick in die Ansicht, dann schaut die Maus umher. Dann richte das Kreuz auf einen Block und klick. Oder drück gleich Enter: der Block in der Mitte.
    } { $esc ->
        [mouse] Esc lässt die Maus los.
        [again] Esc lässt es, wie es war.
       *[off] Esc bricht ab.
    }
world_portal-put-elsewhere = { $what ->
        [point] Die Orte des Wegs setzt man in der Oberwelt.
        [place] { $side ->
            [nether] Dieser Ort ist im Nether.
           *[overworld] Dieser Ort ist in der Oberwelt.
        }
       *[own] { $side ->
            [nether] Das eigene Portal setzt man im Nether.
           *[overworld] Das eigene Portal setzt man in der Oberwelt.
        }
    }
world_portal-put-here = { $at ->
        [portal] Hierhin: das Portal bei x { $x }, y { $y }, z { $z }
        [gem] Hierhin: das Portal im Chunk bei x { $x }, z { $z }
        [solid] Hierhin: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Hierhin: x { $x }, y { $y }, z { $z }
       *[block] Hierhin: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Bleibt, wie es war
       *[no] Nichts gesetzt
    }
world_portal-again = Versetzen
world_portal-put-start = Setzen
world_portal-player = Beim Spieler
    .tip = Dort, wo der Spieler beim letzten Speichern der Welt war
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Nach Koordinaten
world_portal-typed = Koordinate { $k }
world_portal-own-elsewhere = Woanders setzen
world_portal-own-at-point = Auf den Punkt x { $x }, z { $z }
world_portal-place-word = Ort des Portals
world_portal-route-state = { $state ->
        [put] wird gesetzt
        [again] wird versetzt
        [wait] nach Ort { $n }
       *[none] nicht gesetzt
    }
world_portal-route-later = Der Weg erscheint, wenn beide Orte gesetzt sind.
world_portal-route-own = Eigenes Portal im Nether · wird gesetzt
world_portal-route-badge = { $n ->
        [1] Ort 1, wo du losgehst. Klick, um ihn zu versetzen.
       *[other] Ort 2, wohin du gehst. Klick, um ihn zu versetzen.
    }
world_portal-route-click = Einen Ort versetzt du mit „{ world_portal-again }“ bei ihm oder mit einem Klick auf sein Zeichen auf der Karte. Die Chunk-Karten kommen zurück, wenn du „{ world_portal-done }“ drückst.
world_portal-click = Den Ort oder dein eigenes Portal versetzt du mit den Knöpfen in „{ world_portal-plan }“. Die Chunk-Karten kommen zurück, wenn du „{ world_portal-done }“ drückst.
