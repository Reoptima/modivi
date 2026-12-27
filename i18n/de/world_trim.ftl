# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Fällt beim Zuschneiden weg
world_trim-here-picked = Fällt weg: von Hand markiert
world_trim-here-important = Fällt weg: von Hand markiert, obwohl hier etwas Wichtiges ist
world_trim-here-pinned = Bleibt: von Hand festgehalten
world_trim-here-guarded = Bleibt: Etwas Wichtiges ist in der Nähe
world_trim-here-stays = { $n ->
        [0] Bleibt: Nach Zeit wird nichts entfernt
       *[other] Bleibt: Spieler waren hier länger als { $n } Min.
    }
world_trim-here-recent = Bleibt: Hier war vor Kurzem jemand
world_trim-here-played = Bleibt: höchstens { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } von Orten entfernt, an denen gespielt wurde
world_trim-here-finished = Bleibt: Das Spiel hat diesen Ort fertig gemacht
world_trim-here-unreadable = Bleibt: Ließ sich nicht lesen

## The ways to trim
world_trim-ways = Wie zuschneiden
world_trim-way-gentle = Behutsam
    .text = Nur die unfertigen Ränder der Welt, die das Spiel angefangen und liegen gelassen hat.
world_trim-way-usual = Normal
    .text = Wo Spieler kürzer als { $minutes } Min. waren, mehr als { $margin } { $margin ->
        [one] Chunk
       *[other] Chunks
    } von bespielten Orten entfernt. Lässt { $radius } { $radius ->
        [one] Chunk
       *[other] Chunks
    } um Wichtiges in Ruhe.
world_trim-way-strong = Stark
    .text = Wo Spieler kürzer als { $minutes } Min. waren. Lässt { $radius } { $radius ->
        [one] Chunk
       *[other] Chunks
    } um Wichtiges in Ruhe.
world_trim-way-stronger = Sehr stark
    .text = Wo Spieler kürzer als { $minutes } Min. waren. Lässt { $radius } { $radius ->
        [one] Chunk
       *[other] Chunks
    } um Wichtiges in Ruhe.
world_trim-way-own = Eigene
    .text = So, wie unter „{ world_trim-tune }“ eingestellt.
world_trim-tune = Einstellen
world_trim-tune-edges = Bei „{ world_trim-way-gentle }“ zählen Zeit und Alter nicht: Nur die unfertigen Ränder fallen weg.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Dieser Chunk bleibt, egal was die Regeln sagen
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Dieser Chunk fällt weg, auch wenn die Regeln ihn behalten
world_trim-card-rules = Wie die Regeln entscheiden
    .tip = Fällt weg oder bleibt – wie die Regeln oben entscheiden

## Trimming
world_trim-title = Land zuschneiden
    .text = Nimmt die Orte aus der Welt, an denen kaum Spieler waren, und die Welt wird kleiner. Geht später jemand dorthin, erzeugt das Spiel diese Orte neu – so, wie sie vor allen Spielern waren.
world_trim-time = { $n ->
        [0] Nach Zeit nichts entfernen
       *[other] Entfernen, wo Spieler kürzer als { $n } Min. waren
    }
world_trim-radius = In Ruhe lassen um Spieler, Betten, Markierungen und Wertvolles: { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } ({ $blocks } Blöcke)
    .tip = Ein Chunk ist ein Stück der Welt von 16 × 16 Blöcken. Truhen und Fässer schützen nur ihren eigenen Chunk.
world_trim-margin = { $n ->
        [0] Kein Abstand um Orte, an denen gespielt wurde
       *[other] Um Orte, an denen gespielt wurde, bleiben { $n } { $n ->
            [one] Chunk
           *[other] Chunks
        }
    }
    .tip = Orte, an denen Spieler mindestens die Zeit oben verbracht haben. Das Land um sie herum sieht man von dort, und das Spiel und Mods erzeugen es ohnehin um einen Spieler. Unfertige Ränder gehen auch hier weg.
world_trim-margin-from = { $who ->
        [mod] { $name } erzeugt Land bis { $far } { $far ->
                [one] Chunk
               *[other] Chunks
            } um einen Spieler.
        [lan] { $name } erzeugt Land bis { $far } { $far ->
                [one] Chunk
               *[other] Chunks
            } um einen Spieler, wenn die Welt mit „Im LAN öffnen“ geöffnet ist oder auf einem Server läuft.
       *[game] Das Spiel erzeugt Land bis { $far } { $far ->
                [one] Chunk
               *[other] Chunks
            } um einen Spieler: So steht seine Einstellung „Sichtweite“.
    }
world_trim-opened = Geöffnete Truhen behalten
    .tip = Orte, an denen jemand nur eine Truhe geöffnet hat und weitergezogen ist. Ohne Häkchen können sie auch weg, und dort stehen wieder geschlossene Truhen.
world_trim-age = { $n ->
        [0] Egal, wann zuletzt jemand da war
        [7] Und wo seit einer Woche niemand war
        [30] Und wo seit einem Monat niemand war
        [90] Und wo seit drei Monaten niemand war
        [180] Und wo seit einem halben Jahr niemand war
        [365] Und wo seit einem Jahr niemand war
       *[other] Und wo seit { $n } Tagen niemand war
    }
    .tip = Orte, an denen kürzlich jemand war, bleiben, auch wenn er dort wenig Zeit verbracht hat.
world_trim-all = In allen Dimensionen
    .tip = { world_trim-ask-all }
world_trim-hand = Von Hand markieren
    .text = Wähle „{ world_trim-tool-keep }“ oder „{ world_trim-tool-cut }“ und fahre mit der Maus über die Karte. Oder klicke auf einen Chunk und entscheide in seinem Infofeld.
world_trim-tool-look = Ansehen
world_trim-tool-keep = Behalten
world_trim-tool-cut = Entfernen
world_trim-tool-erase = Markierungen löschen
world_trim-brush = Pinsel:
world_trim-brush-frame = Rahmen
    .tip = Ziehe einen Rahmen oder klicke zwei Ecken an. Drücke an jeder Ecke Enter. Pfeile bewegen die Mitte um einen Chunk. Esc verwirft die erste Ecke.
world_trim-hand-count = Festgehalten: { $keep }, von Hand weg: { $cut }
world_trim-hand-clear = Markierungen zurücksetzen
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Rückgängig
    .tip = Rückgängig: { $step }
    .none = Nichts rückgängig zu machen.
world_trim-redo = Wiederholen
    .tip = Wiederholen: { $step }
    .none = Nichts zu wiederholen.
    .keys = { $redo } oder { $also }
world_trim-undone = Rückgängig gemacht: { $step }
world_trim-redone = Wiederholt: { $step }
world_trim-undo-trimmed = Das Land ist schon in der Welt zugeschnitten: Rückgängig machen kannst du es unter „{ history-title }“.
# A step; $n: the chunks it changed.
world_trim-step-keep = „{ world_trim-tool-keep }“ bei { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_trim-step-cut = „{ world_trim-tool-cut }“ bei { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_trim-step-erase = „{ world_trim-tool-erase }“ bei { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_trim-step-rules = „{ world_trim-card-rules }“ bei { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_trim-step-clear = „{ world_trim-hand-clear }“
world_trim-step-spare = „{ world_trim-spare }“ bei { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = „{ $way }“
world_trim-step-tune = eine Änderung unter „{ world_trim-tune }“
world_trim-key-stays = Bleibt
world_trim-key-goes = Fällt weg
world_trim-key-guarded = Bleibt: Wichtiges in der Nähe
world_trim-key-pinned = Von Hand festgehalten
world_trim-key-picked = Von Hand weg
world_trim-key-important = Von Hand weg, aber dort ist Wichtiges
world_trim-plan-chunks = { $n } von { $all } Chunks { $n ->
        [one] fällt
       *[other] fallen
    } weg
world_trim-plan-size = Das Land der Welt wird um { $size } kleiner
world_trim-plan-backup = Die alten Dateien kommen zuerst in die Sicherung, damit sich das Zuschneiden rückgängig machen lässt.
world_trim-plan-unreadable = Chunks, die sich nicht lesen ließen: { $n }. Sie bleiben, wie sie sind.
world_trim-warn = { $n ->
        [one] An einem von Hand markierten Ort ist etwas Wichtiges
       *[other] An von Hand markierten Orten ist etwas Wichtiges
    }
world_trim-warn-time = Spieler waren dort bis zu { $time }
world_trim-warn-mark = In der Nähe: { $what }
world_trim-warn-near = Wertvolles in der Nähe
world_trim-warn-finds = Dort gibt es: { $what }
world_trim-spare = Wichtiges nicht entfernen
    .tip = Die Markierung „{ world_trim-tool-cut }“ an Orten mit Wichtigem aufheben. Sie bleiben.
world_trim-show = Zeigen
    .tip = Diese Orte auf der Karte zeigen
world_trim-spared = { $n ->
        [one] { $n } Chunk mit Wichtigem bleibt
       *[other] { $n } Chunks mit Wichtigem bleiben
    }
world_trim-shown = Orte mit Wichtigem: { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_trim-trimming = Wird zugeschnitten: { $done } von { $all }
world_trim-go = Zuschneiden …
    .reading = Die Welt muss erst zu Ende gelesen werden
    .none = Nichts zu entfernen: Bewege den Regler oder markiere Orte von Hand
    .game = Schließe zuerst das Spiel
    .elsewhere = Diese Welt liegt im Ordner eines anderen Spiels. Wähle dieses Spiel in Modivi, dann lässt sie sich zuschneiden
world_trim-game-open = Das Spiel ist offen: Schließe es und versuche es noch einmal.
world_trim-done = { $n } { $n ->
        [one] Chunk entfernt
       *[other] Chunks entfernt
    }, das Land der Welt ist um { $size } kleiner
world_trim-skipped = Unveränderte Dateien: { $n }.
world_trim-stopped = Das Spiel ist geöffnet. Der Zuschnitt wurde gestoppt. Die übrigen Dateien bleiben unverändert.

## The question before trimming
world_trim-ask = „{ $name }“ zuschneiden?
world_trim-ask-what = In „{ $place }“ { $n ->
        [one] fällt { $n } Chunk
       *[other] fallen { $n } Chunks
    } weg. Das Land der Welt wird um { $size } kleiner.
world_trim-ask-all = Alle Dimensionen werden zugeschnitten. Geschützte Chunks bleiben in allen Dimensionen. Manuell entfernt wird nur hier.
world_trim-ask-again = Kommt jemand wieder an diese Orte, erzeugt das Spiel sie neu – so, wie sie vor allen Spielern waren: ohne Bauten und Spuren.
world_trim-ask-backup = Die alten Dateien kommen in die Sicherung. Der Speicherplatz wird frei, wenn du diese Sicherung unter „{ history-title }“ oder unter „{ space-title }“ löschst.
world_trim-ask-undo = Rückgängig machen kannst du es unter „{ history-title }“. Am besten, bevor du wieder in dieser Welt spielst: Das bringt diese Teile der Welt ganz so zurück, wie sie jetzt sind.
world_trim-ask-go = Zuschneiden
world_trim-ask-wait = Warte ein paar Sekunden und sieh dir noch einmal an, was wegfällt

world_trim-close = Zuschnitt stoppen und Modivi nach der aktuellen Region schließen? Bisherige Änderungen lassen sich unter „{ history-title }“ rückgängig machen.
world_trim-discard = Schließen und manuelle Markierungen für den Zuschnitt in allen Dimensionen verlieren?
world_trim-finishing = Aktuelle Region wird fertig gespeichert …
world_trim-cancelled = Zuschnitt gestoppt. Die übrigen Regionen bleiben unverändert.
world_trim-busy = Warte, bis die Warteschlange abgearbeitet ist.
