## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Kann aktualisiert werden
# While it is not checked which of them go in.
updating-list = Aktualisierungen
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = Wird zusammen damit gebraucht
updating-held = Wegen eines Konflikts nicht möglich
updating-stuck = Gerade nicht möglich
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [keinen Tag alt](term-fresh), deshalb ohne Häkchen
    .ticked = [keinen Tag alt](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } ohne Häkchen: [keinen Tag alt](term-fresh)
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Erschienen { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } auf { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = zusammen mit: { $names }
updating-refuses = funktioniert nicht mit „{ $name }“ { $version }
updating-refused = „{ $name }“ { $version } funktioniert nicht mit dieser Version
updating-needs = braucht die neue Version von „{ $name }“
updating-unread = Nicht geprüft: Die neue Version konnte nicht gelesen werden
# The title when not one can be updated.
updating-none = Aktualisieren geht gerade nicht
updating-checking = Ich prüfe, was zusammen aktualisiert werden kann …
# $error: what went wrong.
updating-failed = Ich konnte nicht prüfen, was aktualisiert werden kann: { $error }
updating-fine = Geprüft: Nach dem, was die Mods selbst schreiben, geht nach der Aktualisierung nichts kaputt.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Wenn du alles Angekreuzte aktualisierst, startet das Spiel nicht: So steht es in den Mods selbst.
# $errors: what went wrong, several joined.
updating-not-read = Nicht alle neuen Versionen konnten gelesen werden: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Auch nötig: { $names }. Ohne { $n ->
        [1] diese Mod
       *[other] diese Mods
    } lässt sich deine Auswahl nicht aktualisieren, deshalb { $n ->
        [1] ist sie
       *[other] sind sie
    } schon angekreuzt.
updating-said-on = Auch angekreuzt: { $names }. „{ $name }“ lässt sich nur zusammen mit { $n ->
        [1] dieser Mod
       *[other] diesen Mods
    } aktualisieren.
updating-said-off = Auch abgewählt: { $names }. Ohne die neue Version von „{ $name }“ { $n ->
        [1] lässt sich diese Mod
       *[other] lassen sich diese Mods
    } nicht aktualisieren.
# The card on the right. $n: how many updates.
updating-card = Wegen eines Konflikts gerade nicht aktualisierbar: { $n }
    .text = Die neuen Versionen dieser Mods funktionieren nicht mit dem, was du installiert hast. Aktualisierst du auch nur eine davon, startet das Spiel nicht. Sobald Versionen ohne Konflikt erscheinen, biete ich die Aktualisierung wieder an.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Konflikt mit dieser Mod:
       *[other] Konflikt mit diesen Mods:
    }
# Under such a mod. $n: how many updates.
updating-holds = verhindert Aktualisierungen: { $n }
updating-blocker-needed = Andere Mods brauchen diese Mod, deshalb kann sie nicht ausgeschaltet werden
updating-blocker-both = Nicht nur diese Mod hält diese Aktualisierungen auf
# The button beside it.
updating-off = Ausschalten und { $n } aktualisieren
# Under it once that was pressed, and the way back.
updating-goes-off = wird ausgeschaltet
updating-keep = Nicht ausschalten
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Gerade nicht aktualisierbar: { $n }
# On the right until a mod is picked.
updating-pick = Klick links auf eine Mod: Hier steht dann, was darin neu ist.
# At the bottom, beside the buttons.
updating-back = Unter „{ history-title }“ kannst du alles rückgängig machen
