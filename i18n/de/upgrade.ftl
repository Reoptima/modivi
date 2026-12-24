
upgrade-loading = Ich suche heraus, welche Spielversionen es gibt …

upgrade-error = Das hat nicht geklappt: Die Liste der Versionen konnte nicht geholt werden – { $error }


upgrade-newest = Du hast schon die neueste Spielversion ({ $version }) – es gibt nichts zu prüfen.

upgrade-target = Neue Version:

upgrade-check = Prüfen

upgrade-snapshots = Testversionen anzeigen

upgrade-snapshots-tip = Snapshots und Pre-Releases: Sie erscheinen vor der echten Version

upgrade-ok = Du kannst auf { $version } wechseln

upgrade-ok-text = Für { $out } { $out ->
        [one] Mod
       *[other] Mods
    } gibt es schon Versionen dafür{ $likely ->
        [0] {""}
        [1] , ein weiterer startet wahrscheinlich auch so
       *[other] , die anderen { $likely } starten wahrscheinlich auch so
    }.

# In place of it when there are no mods.
upgrade-ok-none = In diesem Spiel sind keine Mods, es gibt also nichts zu prüfen.
upgrade-wait = Für Minecraft { $version } sind nicht alle Mods bereit

upgrade-wait-text = Schon erschienen sind { $out } von { $all }{ $likely ->
        [0] {""}
        [one] , ein weiterer startet wahrscheinlich auch so
       *[other] , weitere { $likely } starten wahrscheinlich auch so
    }. { $wait } { $wait ->
        [one] Mod startet noch nicht: Du kannst warten – oder ohne ihn wechseln, dann schalte ich ihn aus.
       *[other] Mods starten noch nicht: Du kannst warten – oder ohne sie wechseln, dann schalte ich sie aus.
    }

upgrade-go-title = Auf { $version } wechseln

upgrade-go-about = Ich aktualisiere, was schon erschienen ist, schalte aus, was dort nicht startet, und stelle den Launcher um. Erst zeige ich es dir und frage nach; mit einem Klick geht alles zurück.

upgrade-go-no-loader = { $loader } für { $version } gibt es noch nicht – du kannst noch nicht wechseln.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Mit einem Klick wechselt Modivi nur Spiele mit Fabric oder Quilt, und dieses hat keinen Mod-Loader. Wähle einfach { $version } im Launcher aus.
upgrade-go-only-fabric-quilt = Mit einem Klick kann ich nur von Fabric und Quilt aus wechseln.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Diese Spielversion wurde anscheinend von Hand eingerichtet. Ich stelle sie nicht selbst um: Was hinzugefügt wurde, ginge verloren. Der Installer von { $loader } legt im Launcher eine neue Version daneben an, und diese bleibt.
upgrade-go-theirs = Die Version dieses Spiels änderst du in { $launcher }, in den Einstellungen der Installation. Die Mods für die neue Version aktualisierst du danach hier. Eine neue daneben legst du auch dort an.

upgrade-go-prism = Die Version dieser Instanz änderst du in { $launcher } selbst. Eine neue mit { $version } und deinen Mods kann Modivi daneben installieren.
upgrade-go-beside = { beside-way } …
upgrade-go = Auf { $version } wechseln …

upgrade-bar-tip = Grüne sind schon erschienen, blaue starten wahrscheinlich, orange noch nicht, graue – unbekannt

upgrade-library = Bibliothek
upgrade-held = braucht { $library }, das gibt es dafür noch nicht

upgrade-version = Version { $version }

upgrade-packs = Ressourcenpakete: Neue Versionen gibt es für { $ok } von { $all } (Pakete funktionieren oft auch ohne Aktualisierung).

upgrade-shaders = Shader: Neue Versionen gibt es für { $ok } von { $all } (Pakete funktionieren oft auch ohne Aktualisierung).

upgrade-ready-out = schon erschienen
    .sub = es gibt Versionen dafür
    .about = Schon erschienen: Für die neue Version gibt es eigene Versionen

upgrade-ready-likely = wahrscheinlich
    .sub = starten auch so
    .about = Starten wahrscheinlich: Der Entwickler hat neue Versionen nicht verboten, aber sicher ist das nicht

upgrade-ready-not-yet = noch nicht
    .sub = starten noch nicht
    .about = Noch nicht erschienen: Sie starten noch nicht, wir warten auf neue Versionen

upgrade-ready-unknown = unbekannt
    .sub = nicht auf Modrinth
    .about = Unbekannt: Sie sind nicht auf Modrinth – schau auf der Seite des Entwicklers nach

upgrade-switch = Auf Minecraft { $mc } wechseln?
    .ok = Auf { $mc } wechseln

upgrade-switch-test = Das ist eine Testversion des Spiels: Sie hat oft Fehler, und Mods dafür gibt es selten.

upgrade-switch-worlds = In { $place } gibt es Dinge aus Mods, die es für { $mc } noch nicht gibt. Geh dort in der neuen Version nicht hinein, bis diese Mods da sind – sonst sind ihre Dinge für immer weg.

upgrade-switch-up = Aktualisieren
    .card = aktualisiere ich
    .short = es gibt Versionen dafür
    .about = Ich lade von Modrinth die Versionen herunter, die für { $mc } gemacht sind. Die alten Dateien kommen in die Sicherung.

upgrade-switch-keep = Behalten
    .card = behalte ich
    .short = starten wahrscheinlich
    .about = Diese Mods fasse ich nicht an – bei jedem steht, warum. Wahrscheinlich starten sie auch so, aber sicher ist das nicht.

upgrade-switch-off = Ausschalten
    .card = schalte ich aus
    .short = starten noch nicht
    .about = Neue Versionen gibt es noch nicht, und die alten starten im neuen Spiel nicht. Die Dateien bleiben: Du schaltest sie ein, wenn die neuen da sind. Wenn du das Häkchen wegnimmst, bleibt der Mod eingeschaltet – und das Spiel startet dann wahrscheinlich nicht.

upgrade-switch-kept = { $name } – { $why }
upgrade-switch-held = { $name } – braucht { $library }, das gibt es dafür noch nicht
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } – neuer Mod, ohne ihn läuft nicht: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Nicht vollständig geprüft, ein Teil der Datei ließ sich vorab nicht lesen: { $names }

upgrade-step-worlds =
    Ich kopiere
    die Welten
    .tip = Vor dem Wechsel kopiere ich die angehakten Welten. Klappt auch nur eine Kopie nicht, beginnt der Wechsel nicht.
upgrade-step-loader =
    { $name } { $loader }
    für { $mc }
    .tip = Ich installiere den Mod-Loader für die neue Version und stelle deine Installation im Launcher darauf um. Der Speicher und ihre anderen Einstellungen bleiben.

upgrade-step-mods =
    Mods aktualisieren
    und ausschalten
    .tip = Neue Versionen lade ich nur von Modrinth herunter und prüfe sie. Ich lösche nichts: Alte Dateien kommen in die Sicherung, ausgeschaltete bleiben im Ordner.

upgrade-step-play =
    „Spielen“ –
    der Launcher lädt das Spiel
    .tip = Das Spiel { $mc } lädt der Launcher herunter, wenn du auf „Spielen“ klickst. Das dauert ein paar Minuten.

upgrade-step-undo =
    Anders überlegt?
    „Rückgängig“
    .tip = Mit einem Klick unter „{ history-title }“ ist alles wieder wie vorher. Welten, die du schon in der neuen Version geöffnet hast, kommen aus den Kopien von vor dem Wechsel zurück.

upgrade-window-how = SO LÄUFT ES

upgrade-window-mods = WAS MIT DEN MODS PASSIERT


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
