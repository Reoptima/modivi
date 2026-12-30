history-title = Was Modivi geändert hat
history-hint = Jede Änderung lässt sich rückgängig machen: Die alten Dateien warten in Kopien.
history-reading = Ich lese, was sich geändert hat …
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Hier gibt es noch keine Änderungen, die man rückgängig machen kann.

history-total = Die Kopien belegen { $size }

history-free = Platz freimachen …
    .tip = Öffnet „Speicherplatz“: Dort kannst du alle Kopien, die älter als ein Monat sind, auf einmal löschen
history-folder = Ordner mit den Kopien öffnen


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = gemeinsame Dateien mit dem Eintrag vom { $when } – sie belegen nur einmal Platz

history-what-exactly = Was genau: { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }
history-old = alter Eintrag: Entfernte Dateien kommen zurück, neue Versionen bleiben – was dann übrig ist, zeigt dir die Seite „Mein Spiel“
history-ai = Von der KI gemacht
history-undo = Rückgängig machen

history-delete-tip = Kopie endgültig löschen. Diese Änderung lässt sich danach nicht mehr rückgängig machen.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Kopie endgültig löschen: { $what }


history-step-on = eingeschaltet: { $file }
history-step-off = ausgeschaltet: { $file }
history-step-replaced = ersetzt: { $file }

history-step-swapped = { $old }, stattdessen { $new }
history-step-removed = entfernt: { $file }
history-step-added = hinzugefügt: { $file }



history-files = { $act ->
        [updated] Aktualisiert
        [added] Installiert
        [removed] Entfernt
        [off] Ausgeschaltet
        [on] Eingeschaltet
       *[changed] Geändert
    }: { $what }

history-trim = Welt „{ $world }“ zugeschnitten

history-settings = Mod-Einstellungen geändert: { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }
history-options = Spieleinstellungen geändert
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Geändert: { $what }
history-launcher = Installation im Launcher geändert

history-world = { $act ->
        [added] Welt „{ $name }“ hinzugefügt
        [removed] Welt „{ $name }“ entfernt
       *[changed] Welt „{ $name }“ aus der Kopie zurückgeholt
    }

history-mixed = { $n } { $n ->
        [one] Datei
       *[other] Dateien
    } geändert: { $parts }

history-undone = Wieder wie vorher: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] Mod
           *[other] Mods
        }
        [pack] { $n } { $n ->
            [one] Ressourcenpaket
           *[other] Ressourcenpakete
        }
        [shader] { $n } { $n ->
            [one] Shader
           *[other] Shader
        }
        [plugin] { $n } { $n ->
            [one] Plugin
           *[other] Plugins
        }
       *[datapack] { $n } { $n ->
            [one] Datenpaket
           *[other] Datenpakete
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] Mod
           *[other] Mods
        }
        [pack] { $n } { $n ->
            [one] Ressourcenpaket
           *[other] Ressourcenpakete
        }
        [shader] { $n } { $n ->
            [one] Shader
           *[other] Shader
        }
        [plugin] { $n } { $n ->
            [one] Plugin
           *[other] Plugins
        }
       *[datapack] { $n } { $n ->
            [one] Datenpaket
           *[other] Datenpakete
        }
    } – { $names }

history-what-file = { $kind ->
        [mod] Mod
        [pack] Ressourcenpaket
        [shader] Shader
        [plugin] Plugin
       *[datapack] Datenpaket
    } „{ $name }“

history-what-settings = Mod-Einstellungen: { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }
history-what-options = Spieleinstellungen
history-what-launcher = Installation im Launcher

history-what-world = Welt „{ $name }“

history-what-mixed = { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }: { $parts }

history-part-mods = Mods
history-part-packs = Ressourcenpakete
history-part-shaders = Shader
history-part-datapacks = Datenpakete
history-part-plugins = Plugins
history-part-worlds = Welten
history-part-settings = Mod-Einstellungen
history-part-options = Spieleinstellungen
history-part-launcher = Launcher
history-part-other = andere Dateien



history-undo-what = { $what } – { $ago }
history-undo-note = Dateien, die nach dieser Änderung dazugekommen sind, werden nicht gelöscht: Sie kommen ebenfalls in eine Kopie, und das kannst du rückgängig machen.



history-delete-ask = Kopie endgültig löschen – { $size }?
    .text = Die Mods, Welten und Einstellungen selbst ändern sich nicht. Aber diese Änderung lässt sich dann nicht mehr rückgängig machen.
history-delete-shared = Kopie endgültig löschen – gibt { $size } frei?
    .text = Ein Teil ihrer Dateien ist auch im Eintrag vom { $when }: Dort bleiben sie, und dieser Eintrag lässt sich weiter rückgängig machen. Die Mods, Welten und Einstellungen selbst ändern sich nicht, aber diese Änderung lässt sich dann nicht mehr rückgängig machen.
history-delete-go = { common-delete-forever }

history-unfinished = nicht fertig: Modivi wurde mitten in den Änderungen geschlossen. „Rückgängig machen“ entfernt auch, was schon drin war.

history-bulk-hint = – mit Häkchen kannst du gleich mehrere rückgängig machen oder ihre Kopien löschen

history-bulk-undo = Rückgängig machen ({ $n })
    .tip = Die angehakten Änderungen nacheinander rückgängig machen, die neueste zuerst

history-bulk-delete = Kopien löschen ({ $n })
    .tip = Die Kopien der angehakten Änderungen endgültig löschen. Diese Änderungen lassen sich danach nicht mehr rückgängig machen.

history-undo-many = { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    } rückgängig machen?
    .note = Sie werden nacheinander rückgängig gemacht, die neueste zuerst. Klappt eine nicht ganz, fasse ich die übrigen nicht an, damit die Dateien nicht durcheinanderkommen. Dateien, die nach diesen Änderungen dazugekommen sind, werden nicht gelöscht: Sie kommen ebenfalls in Kopien.

history-undo-task = Rückgängig machen: { $what }

history-delete-many = Kopien von { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    } endgültig löschen – { $size } werden frei?
    .text = Deine Mods, Welten und Einstellungen bleiben, wie sie sind. Aber diese Änderungen lassen sich danach nicht mehr rückgängig machen.
    .shared = Einige ihrer Dateien stecken auch in anderen Einträgen: Dort bleiben sie, und diese Einträge lassen sich weiter rückgängig machen. Deine Mods, Welten und Einstellungen bleiben, wie sie sind, aber diese Änderungen lassen sich danach nicht mehr rückgängig machen.

history-newer-change = Einige Dateien wurden später erneut geändert. Wenn du nur die ältere Kopie wiederherstellst, können zwei Versionen im Spiel bleiben.

history-instance-limit = Der Eintrag verschwindet aus der Modrinth App. Erneutes Rückgängigmachen stellt nur Dateien wieder her.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } von { $from } auf { $to }
# The game's memory in GB, before and after.
history-said-memory = Spielspeicher von { $from } auf { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = Einstellungen von { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = Einstellungen von { $name } – { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = Spieleinstellungen – { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Simulationsweite
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Frühere Versionen zurückgeholt: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Warum: { $why }
