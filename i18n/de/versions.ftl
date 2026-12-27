versions-title = Versionen von „{ $name }“

versions-hint = Klick auf eine Version, um zu sehen, was darin neu ist. Wenn die neue Probleme macht, kannst du zur früheren zurück.
    .new = Klick auf eine Version, um zu sehen, was darin neu ist. „Empfohlen“ ist die, die der Knopf „{ catalog-install }“ installiert.

versions-changes = Änderungen in { $version }
versions-author = Hinweise des Autors
versions-pending = Vor dem Ersetzen prüft Modivi die Datei und die aktiven Mods.
versions-choose = { $version } wählen …
versions-loading = Ich suche heraus, welche Versionen es gibt …

versions-failed = Das hat nicht geklappt: { $error }

versions-none = Auf Modrinth gibt es keine passende Version für dein Spiel.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Manche Mods funktionieren mit der älteren Version vielleicht nicht, auch wenn die Prüfung keine Probleme findet.
versions-unknown-file = „{ $name }“ konnte nicht mit Modrinth abgeglichen werden. Ohne diese Prüfung bleibt der Mod unverändert.
versions-unchecked = Kompatibilität unklar. Prüfe die Verbindung zu Modrinth, Spielversion, Mod-Variante und Update-Kanal. Die Datei wurde nicht ersetzt.
versions-changed = Das Spiel oder seine Dateien haben sich geändert. Prüfe erneut und wähle die Version noch einmal.
versions-requires = { $what ->
        [version] „{ $name }“ braucht den Mod „{ $mod }“ genau in Version { $version }.
        [other] „{ $name }“ braucht eine bestimmte Version des Mods „{ $mod }“. Welche, ließ sich nicht herausfinden.
        [mod] „{ $name }“ braucht den Mod „{ $mod }“, und der ist nicht unter den eingeschalteten.
       *[nothing] „{ $name }“ braucht noch einen Mod von Modrinth. Sein Name ließ sich nicht herausfinden.
    }

versions-newer = Neuer als deine · { $n }

versions-now = Jetzt installiert

versions-older = Älter

versions-beta = Beta
    .tip = Eine Testversion: Der Autor prüft sie noch, sie kann Fehler haben.

versions-alpha = Alpha
    .tip = Eine frühe Testversion: Der Autor hat gerade erst angefangen, sie zu prüfen. Sie kann oft Fehler haben.

versions-row = { $version }{ $tag }, { $date }

versions-brings = Was neu ist, wenn du auf { $version } aktualisierst

versions-takes = Was wegfällt, wenn du zu { $version } zurückgehst

versions-own = Was in { $version } neu ist

versions-is-now = Diese Version ist jetzt installiert

versions-update = Auf { $version } aktualisieren

versions-back = Zurück zu { $version } …
    .tip = Die jetzt installierte kommt in die Sicherung, du kannst sie unter „{ history-title }“ zurückholen

versions-pin = Festhalten, damit „Alles aktualisieren“ sie nicht anrührt

versions-all = Für dein Spiel

versions-variants = { $n } { $n ->
        [one] Variante
       *[other] Varianten
    }

versions-advised = empfohlen

versions-variant = Variante
    .pick = Diese Version gibt es in mehreren Dateien. Wähl die, die installiert werden soll: Modivi weiß nicht, welche du brauchst.
    .switch = Variante „{ $variant }“ installieren

versions-install = Diese Version installieren

versions-hold = Nicht von selbst aktualisieren
    .tip = { care-pin-tip } { care-pin-update-tip }
