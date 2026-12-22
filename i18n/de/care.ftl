# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Diese Version festhalten
care-pin-tip = Dann lässt „Alles aktualisieren“ diese Datei in Ruhe, und sie bekommt kein Update-Zeichen. Selbst aktualisieren kannst du sie immer.
care-pin-on = Festgehalten: „Alles aktualisieren“ lässt die Datei in Ruhe.
care-pin-held = Version { $version } ist da, aber die Datei ist festgehalten und aktualisiert sich deshalb nicht von selbst.
care-pin-update = Trotzdem aktualisieren
care-pin-update-tip = Er bleibt festgehalten, dann auf der neuen Version.
care-pin-mark = Festgehalten: „Alles aktualisieren“ lässt ihn in Ruhe
care-pin-mark-held = Festgehalten. Neue Version: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = „{ $a }“ und „{ $b }“ funktionieren nicht zusammen: Beide ändern, wie das Spiel die Welt zeichnet. Das Spiel startet vielleicht nicht oder stürzt ab.
care-known-shaders = „{ $a }“ und „{ $b }“ funktionieren nicht zusammen: Beide bringen Shader und kommen sich in die Quere. Das Spiel startet vielleicht nicht oder stürzt ab.
care-known-replaced = „{ $b }“ kann schon alles, was „{ $a }“ gemacht hat, und zusammen kommen sie sich in die Quere.
care-known-fix = „{ $name }“ ausschalten

## Abandoned mods
care-stale = „{ $name }“ wurde lange nicht aktualisiert: zuletzt vor mehr als { $years ->
        [1] einem Jahr
       *[other] { $years } Jahren
    }, und auf Modrinth gibt es keine Version für { $mc }. Solange er läuft, ist alles gut.
care-archived = Die Entwickler arbeiten nicht mehr an „{ $name }“: Auf Modrinth ist er archiviert. Solange er läuft, ist alles gut.
care-stale-home = { care-stale } Ähnliche Mods findest du auf seiner Seite.
care-archived-home = { care-archived } Ähnliche Mods findest du auf seiner Seite.
care-similar = Ähnliche Mods
care-similar-wait = Ich suche ähnliche Mods …
care-similar-none = Für dein Spiel habe ich keine ähnlichen Mods gefunden.
care-similar-error = Die Suche nach ähnlichen Mods hat nicht geklappt: { $error }
care-similar-tip = Die Seite dieses Mods öffnen
care-similar-line = { $author } · { $count } { $n ->
        [one] Download
       *[other] Downloads
    } · { $about }
