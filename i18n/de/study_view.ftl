study_view-name = Untersuchen
    .tip = Lineal und Rahmen: wie viele Blöcke zwischen zwei Orten liegen, was im Rahmen ist, wo Erz liegt und was wächst.
study_view-done = Fertig
    .tip = Lineal und Rahmen schließen (Esc)
study_view-ruler = Lineal
study_view-frame = Rahmen
study_view-hint = { $mode ->
        [fly] Richte das Fadenkreuz auf einen Block und klicke oder drücke Enter:
       *[orbit] Klicke auf einen Block oder zeige darauf und drücke Enter:
    } { $what ->
        [ruler] { $step ->
            [second] das ist der zweite Punkt des Lineals.
           *[first] das ist der erste Punkt des Lineals.
        }
       *[frame] { $step ->
            [second] das ist die zweite Ecke des Rahmens.
           *[first] das ist die erste Ecke des Rahmens.
        }
    } { $mode ->
        [fly] Esc gibt die Maus frei, noch einmal Esc schließt.
       *[orbit] Esc schließt.
    }

study_view-said-point = Punkt: x { $x }, y { $y }, z { $z }
study_view-said-frame = Rahmen { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Punkt { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Klicke auf zwei Blöcke, dann zeigt das Lineal, wie weit sie auseinander liegen.
study_view-diff = Unterschied
study_view-with-ends = Blöcke mit Enden
study_view-along-x = Entlang x (Ost–West)
study_view-along-y = Entlang y (Höhe)
study_view-along-z = Entlang z (Süd–Nord)
study_view-straight = Direkt: { $tenth ->
        [0] { $whole } { $whole ->
            [one] Block
           *[other] Blöcke
        }
       *[other] { $whole },{ $tenth } Blöcke
    }
study_view-copy-points = Koordinaten
    .tip = Die Koordinaten beider Punkte kopieren
study_view-go-second = Zum zweiten Punkt
    .tip = Die 3D-Ansicht springt zum zweiten Punkt.
study_view-reset = Zurücksetzen
study_view-copied = Kopiert

study_view-frame-hint = Klicke auf zwei Blöcke: Das sind die Ecken des Rahmens. Alles darin wird gezählt, auch im massiven Gestein.
study_view-frame-second = Klicke jetzt auf die zweite Ecke.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] Feld
       *[other] Felder
    }
study_view-sides = Seiten
    .tip = Jede Seite des Rahmens um eine genaue Zahl von Blöcken verschieben
study_view-new = Neuer Rahmen
    .tip = Diesen Rahmen entfernen und einen anderen setzen
study_view-edge = Weiter geht der Rahmen nicht: Dort enden die geladenen Blöcke. Verschiebe die Ansicht oder wähle in „{ world_map-3d-looks }“ ein größeres Gebiet.
study_view-reading = Zähle, was darin ist …
study_view-west = Westen
study_view-east = Osten
study_view-bottom = Unten
study_view-top = Oben
study_view-north = Norden
study_view-south = Süden
study_view-less = { $side }: einen Block weniger
study_view-more = { $side }: einen Block mehr
study_view-handle = { $side }: ziehen, um diese Seite des Rahmens zu verschieben

study_view-tab-blocks = Blöcke · { $n }
study_view-tab-things = Gegenstände · { $n }
study_view-tab-ore = Erz · { $n }
study_view-tab-farm = Farm

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] Stapel
           *[other] Stapel
        }
       *[other] { $stacks } { $stacks ->
            [one] Stapel
           *[other] Stapel
        } und { $rest }
    }
study_view-copy-list = Als Liste kopieren
    .tip = Die Liste kopieren, um sie in Notizen oder einen Chat einzufügen

study_view-total = Insgesamt { $n } { $n ->
        [one] Block
       *[other] Blöcke
    }: { $slots } { $slots ->
        [one] Platz
       *[other] Plätze
    }{ $fits ->
        [1] , passt ins Inventar.
       *[0] , das sind { $boxes } { $boxes ->
            [one] Shulkerkiste
           *[other] Shulkerkisten
        }.
    }
study_view-blocks-note = Gezählt wie im Spiel: Tür und Bett sind ein Gegenstand für zwei Felder, eine doppelte Stufe sind zwei Stufen. Luft, Wasser und Lava zählen nicht.

study_view-holders = { $n } { $n ->
        [one] Behälter
       *[other] Behälter
    } im Rahmen
study_view-things-note = Mit dem Inhalt der Shulkerkisten. Klicke auf einen Gegenstand, dann zeigt der Rahmen, wo er liegt.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = am meisten bei { $at }
study_view-ore-by-height = { $name } nach Höhe
study_view-ore-deep = Davon im Tiefenschiefer: { $n }
study_view-ore-all = Alle Erze zeigen
study_view-ore-note = Im Rahmen ist nur Erz zu sehen. Klicke auf ein Erz: Dann bleibt nur es, und darunter steht, in welcher Höhe es liegt.

study_view-mobs = Tiere und Kreaturen
study_view-young = { $n ->
        [one] { $n } Jungtier
       *[other] { $n } Jungtiere
    }
study_view-crops = Pflanzen
study_view-ripe = { $n } reif
study_view-farm-note = Reif heißt: Es kann schon geerntet werden.

study_view-saved = Alles ist so wie beim letzten Speichern der Welt.
