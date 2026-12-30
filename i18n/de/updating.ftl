## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Kann aktualisiert werden
# While it is not checked which of them go in.
updating-list = Aktualisierungen
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = Wird zusammen damit gebraucht
updating-held = Wegen eines Konflikts nicht möglich
updating-stuck = { $what ->
        [new] Lässt sich gerade nicht installieren
       *[old] Gerade nicht möglich
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Erschienen { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } auf { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = zusammen mit: { $names }
updating-refuses = funktioniert nicht mit „{ $name }“ { $version }
updating-refused = „{ $name }“ { $version } funktioniert nicht mit dieser Version
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] „{ $name }“ { $version } verwendet Teile dieser Mod, die es in dieser Version nicht gibt
       *[0] „{ $name }“ { $version } verwendet Teile dieser Mod, die es in dieser Version nicht gibt, und funktioniert dann vielleicht nicht richtig
    }
updating-needs = { $what ->
        [new] braucht „{ $name }“, und das lässt sich gerade nicht installieren
       *[old] braucht die neue Version von „{ $name }“
    }
# Under a new mod that is here already.
updating-twice = schon installiert: „{ $name }“ { $version }
updating-unread = Nicht geprüft: Die Datei konnte nicht gelesen werden
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Nicht vollständig geprüft: Ein Teil der Datei ließ sich vorab nicht lesen
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Nicht vollständig geprüft: Benötigt wird „{ $name }“, und das wurde nicht ganz gelesen
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] Ressourcenpaket
        [shader] Shader
       *[datapack] Datenpaket
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = neuer Mod, nötig für: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = { $name } { $version } installieren
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Diesen Mod hast du noch nicht. Seine Beschreibung wurde nicht geladen.
# Over it: a mod that is not here yet.
updating-about = Was das für ein Mod ist: { $name }
# The title when not one can be updated.
updating-none = Aktualisieren geht gerade nicht
updating-checking = { $what ->
        [new] Ich prüfe, ob das zu deinen anderen Mods passt …
       *[old] Ich prüfe, was zusammen aktualisiert werden kann …
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Ich konnte nicht prüfen, ob das zu deinen anderen Mods passt: { $error }
       *[old] Ich konnte nicht prüfen, was aktualisiert werden kann: { $error }
    }
updating-fine = { $what ->
        [new] Geprüft: Nach dem, was die Mods selbst schreiben, geht nichts kaputt.
       *[old] Geprüft: Nach dem, was die Mods selbst schreiben, geht nach der Aktualisierung nichts kaputt.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] Wenn du alles Angekreuzte installierst, startet das Spiel nicht: So steht es in den Mods selbst.
       *[old] Wenn du alles Angekreuzte aktualisierst, startet das Spiel nicht: So steht es in den Mods selbst.
    }
# $errors: what went wrong, several joined.
updating-not-read = Nicht alle Dateien konnten gelesen werden: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Sobald die Dateien geladen sind, prüfe ich sie vollständig. Finde ich ein Problem, ersetze ich nichts und sage dir Bescheid.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Auch nötig: { $names }. Ohne { $n ->
        [1] diesen Mod
       *[other] diese Mods
    } lässt sich deine Auswahl nicht aktualisieren, deshalb { $n ->
        [1] ist sie
       *[other] sind sie
    } schon angekreuzt.
updating-said-on = { $what ->
        [new] Auch angekreuzt: { $names }. „{ $name }“ lässt sich nur zusammen mit { $n ->
                [1] diesem Mod
               *[other] diesen Mods
            } installieren.
       *[old] Auch angekreuzt: { $names }. „{ $name }“ lässt sich nur zusammen mit { $n ->
                [1] diesem Mod
               *[other] diesen Mods
            } aktualisieren.
    }
updating-said-off = Auch abgewählt: { $names }. Ohne die neue Version von „{ $name }“ { $n ->
        [1] lässt sich dieser Mod
       *[other] lassen sich diese Mods
    } nicht aktualisieren.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Auch angekreuzt: { $names }. „{ $name }“ wird nur zusammen damit gebraucht.
updating-said-without = { $what ->
        [new] Ohne das Häkchen bei „{ $name }“ lässt sich nicht installieren: { $names }. Auch hier ist das Häkchen weg.
       *[old] Ohne „{ $name }“ lässt sich nicht aktualisieren: { $names }. Auch hier ist das Häkchen weg.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Auch abgewählt: { $names }. Ohne den Rest wird das nicht gebraucht.
# The card on the right. $n: how many updates.
updating-card = Wegen eines Konflikts gerade nicht aktualisierbar: { $n }
    .text = Die neuen Versionen dieser Mods funktionieren nicht mit dem, was du installiert hast. Aktualisierst du auch nur eine davon, startet das Spiel nicht. Sobald Versionen ohne Konflikt erscheinen, biete ich die Aktualisierung wieder an.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Konflikt mit diesem Mod:
       *[other] Konflikt mit diesen Mods:
    }
# Under such a mod. $n: how many updates.
updating-holds = verhindert Aktualisierungen: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Es gibt davon eine Alpha-Version, { $version }, die laut Beschreibung passt.
       *[beta] Es gibt davon eine Beta-Version, { $version }, die laut Beschreibung passt.
    } Solche Versionen biete ich an, wenn du sie unter „{ setup-title }“ → „{ setup-channel-title }“ auswählst.
updating-blocker-needed = Andere Mods brauchen diesen Mod, deshalb kann er nicht ausgeschaltet werden
updating-blocker-both = { $what ->
        [new] Nicht nur dieser Mod steht im Weg
       *[old] Nicht nur dieser Mod hält diese Aktualisierungen auf
    }
# The button beside it.
updating-off = Ausschalten und { $n } aktualisieren
# Under it once that was pressed, and the way back.
updating-goes-off = wird ausgeschaltet
updating-keep = Nicht ausschalten
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Gerade nicht aktualisierbar: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Klick links auf einen Mod: Hier steht dann, was er ist oder was darin neu ist.
       *[old] Klick links auf einen Namen: Hier steht dann, was neu ist.
    }
# At the bottom, beside the buttons.
updating-back = Unter „{ history-title }“ kannst du alles rückgängig machen
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Neue Mods
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = Wird zusammen damit aktualisiert
# Under one of them, small. $names: the mods that need it.
updating-wanted = die neue Version ist nötig für: { $names }
