main-logo-tip = Modivi – vom lateinischen modus vivendi, „eine Art, miteinander auszukommen“: damit die Mods gut miteinander auskommen

main-help-tip = So benutzt du das Programm: ein kurzer Rundgang

main-lang-tip = Sprache

main-tagline = Ordnung in Minecraft-Mods und -Welten

main-game = Spiel
    .none = Nicht gefunden
    .tip = Die Installation, deren Mods Modivi prüft. Meist die, die du zuletzt gespielt hast.
    .tip-others = Welche Installation geprüft wird: aus dem Minecraft-Launcher oder aus einem anderen Launcher.

main-game-instance = { $name } ({ $launcher })

main-play = Spielen
    .open = Spiel ist offen

main-play-running = Das Spiel ist schon offen

main-play-lost = Ich öffne { $launcher ->
        [prism] den Prism Launcher
        [modrinth] die Modrinth App
        [curseforge] die CurseForge App
        [atlauncher] den ATLauncher
       *[official] den Minecraft-Launcher
    }. Aber spiel noch nicht in { $place }: Dort wurde mit „{ $name }“ gespielt, und jetzt fehlt er – alles von ihm geht dort verloren. Wie du das behebst, steht auf der Seite „Mein Spiel“.

main-play-errors = Ich öffne { $launcher ->
        [prism] den Prism Launcher
        [modrinth] die Modrinth App
        [curseforge] die CurseForge App
        [atlauncher] den ATLauncher
       *[official] den Minecraft-Launcher
    }. Aber behebe zuerst { $n } Fehler auf der Seite „Mein Spiel“ – sonst startet das Spiel vielleicht nicht.

main-play-ready = { $launcher ->
        [prism] Ich öffne den Prism Launcher – starte dort die Instanz „{ $game }“
        [modrinth] Ich öffne die Modrinth App – starte dort die Instanz „{ $game }“
        [curseforge] Ich öffne die CurseForge App – starte dort die Instanz „{ $game }“
        [atlauncher] Ich öffne den ATLauncher – starte dort die Instanz „{ $game }“
       *[official] Ich öffne den Minecraft-Launcher – klick dort auf „Spielen“
    }

main-launcher-opening = Ich öffne { $launcher ->
        [prism] den Prism Launcher
        [modrinth] die Modrinth App
        [curseforge] die CurseForge App
        [atlauncher] den ATLauncher
       *[official] den Minecraft-Launcher
    } …

main-launcher-failed = { $launcher ->
        [prism] Das hat nicht geklappt: Der Prism Launcher ließ sich nicht öffnen
        [modrinth] Das hat nicht geklappt: Die Modrinth App ließ sich nicht öffnen
        [curseforge] Das hat nicht geklappt: Die CurseForge App ließ sich nicht öffnen
        [atlauncher] Das hat nicht geklappt: Der ATLauncher ließ sich nicht öffnen
       *[official] Das hat nicht geklappt: Der Minecraft-Launcher ließ sich nicht öffnen
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Der Minecraft-Launcher
    } wurde auf diesem Computer nicht gefunden. Öffne ihn selbst.

main-refresh = Neu prüfen
    .tip = Die Dateien und Aktualisierungen noch einmal ansehen

main-checked = { $n ->
        [0] Noch nichts zu prüfen
        [one] { $n } Datei in { $whole },{ $tenths } s geprüft
       *[other] { $n } Dateien in { $whole },{ $tenths } s geprüft
    }

main-offline = Keine Verbindung zu Modrinth – Aktualisierungen wurden nicht geprüft
main-offline-down = Modrinth funktioniert gerade nicht – Aktualisierungen wurden nicht geprüft
main-offline-closed = Modrinth lässt dieses Netzwerk nicht herein – Aktualisierungen wurden nicht geprüft
main-offline-busy = Modrinth bittet, eine Minute zu warten – Aktualisierungen wurden nicht geprüft
main-offline-old = Modrinth antwortet dieser Modivi-Version nicht mehr – aktualisiere Modivi
main-offline-clock = Die Uhr des Computers geht wohl falsch – Aktualisierungen wurden nicht geprüft
main-offline-swapped = Etwas greift in die Verbindung zu Modrinth ein (Virenschutz, Schul- oder Arbeitsnetzwerk) – Aktualisierungen wurden nicht geprüft
main-offline-remembered = Die Mods werden so gezeigt, wie Modrinth sie { $ago } kannte.

main-nav-home = Mein Spiel

main-nav-build = Meine Mods

main-nav-catalog = Neues finden

main-nav-crashes = Abstürze

main-nav-more = Mehr

main-running = Das Spiel ist gerade offen
    .text = Installieren und aktualisieren geht: Alles kommt rein, sobald du das Spiel schließt.

main-loading = Ich schaue nach, was du installiert hast …

main-loader = { $loader } auf { $version } aktualisieren?
    .ok = Aktualisieren
    .note = Ich mache dasselbe wie das { $name }-Installationsprogramm: Ich füge die neue Version hinzu und stelle deine Installation im Launcher darauf um. Deine Mods bleiben, wo sie sind.
    .note-own = Ich ersetze in der Datei dieser Version nur die Teile von { $name }, alles andere darin bleibt, wie es war. Den neuen Loader bekommen alle Installationen, die diese Version starten. Deine Mods bleiben, wo sie sind.

main-memory = Dem Spiel { $gb } GB Speicher geben?
    .ok = Geben
    .note = Ich ändere in deiner Installation im Minecraft-Launcher nur den Speicher (bei „[JVM-Argumente](term-jvm-args)“ die Zahl hinter -Xmx). Alles andere bleibt, wie es war.

main-close-launcher = Schließe vorher den Minecraft-Launcher, sonst überschreibt er vielleicht seine Einstellungen. Rückgängig machen kannst du alles unter „{ history-title }“.

main-update-files = { $kind ->
        [mods] { $n } { $n ->
            [one] Mod
           *[other] Mods
        } aktualisieren?
        [packs] { $n } { $n ->
            [one] Ressourcenpaket
           *[other] Ressourcenpakete
        } aktualisieren?
        [shaders] { $n } { $n ->
            [one] Shader
           *[other] Shader
        } aktualisieren?
        [datapacks] { $n } { $n ->
            [one] Datenpaket
           *[other] Datenpakete
        } aktualisieren?
       *[files] { $n } { $n ->
            [one] Datei
           *[other] Dateien
        } aktualisieren?
    }
    .ok = Aktualisieren
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Modivi prüft die heruntergeladene Datei und die aktiven Mods vor dem Ersetzen. Bei einem neuen Konflikt oder einer unvollständigen Prüfung bleibt dein Mod unverändert.
main-back-files = { $n ->
        [1] Zur alten Version zurück?
       *[other] Zu den alten Versionen von { $n } Dateien zurück?
    }
    .ok = Zurückgehen

main-remove-files = { $n } { $n ->
        [one] Datei
       *[other] Dateien
    } entfernen?
    .ok = Entfernen

main-remove-some = Ausgewähltes entfernen ({ $n })?

main-off-files = { $n } { $n ->
        [one] Datei
       *[other] Dateien
    } ausschalten?
    .ok = Trotzdem ausschalten

main-needed-by = Von „{ $name }“ hängen diese ab: { $users }. Ohne ihn funktionieren sie nicht mehr.

main-worlds-risk = Mit „{ $name }“ wurde in { $place } gespielt. Wenn du ohne ihn dort hineingehst, ist alles, was von ihm stammt (Bauten, Gegenstände, Kreaturen), für immer weg. Solange du nicht hineingehst, ist nichts verloren: Du kannst den Mod zurückholen.

main-update-line = { $name }: von { $from } auf { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    } vornehmen?
    .ok = Ändern
main-group-off = Kann Modivi nicht selbst beheben – du kannst sie ausschalten
main-changes-left = { $n ->
        [one] Für { $n } weiteres Problem gibt es keinen Knopf: Was zu tun ist, steht beim Problem selbst unter „{ main-nav-home }“.
       *[other] Für { $n } weitere Probleme gibt es keinen Knopf: Was zu tun ist, steht bei jedem unter „{ main-nav-home }“.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = „{ $name }“ entfernen ({ $file })
main-change-off = „{ $name }“ ausschalten
main-change-on = „{ $name }“ einschalten
# $to: the new version (may end with a mark like " (Beta)").
main-change-update = „{ $name }“ auf { $to } aktualisieren
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Einstellungsdatei { $file } ändern
main-change-other = Eine weitere Korrektur

main-switch-stopped = Ich habe die Mods nicht angefasst: Der Launcher ist bei der alten Spielversion geblieben

main-failed-error = Das hat nicht geklappt: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = Mods { $mods }, Bibliotheken { $libraries }, Ressourcenpakete { $packs }, Shader { $shaders }, Datenpakete { $datapacks }, auf Modrinth { $known }

main-check-offline = Modrinth nicht erreichbar: { $error }

main-check-error = FEHLER

main-check-warning = WARNUNG

main-check-info = INFO

main-check-update = UPDATE

main-check-crash = ABSTURZ

main-check-page = Seite des Mods: { $url }
main-check-site = Seite von { $loader }: { $url }

main-check-not-in-all = nicht in „Alles aktualisieren“ enthalten

main-check-came-back = war schon weg und kam wieder

main-check-quiet = nicht wiedergekommen: ruhige Spiele danach: { $n }

main-check-suspects = Verdächtige: { $names }

main-check-changed = geändert seit dem Spiel { $game }: { $list }

main-check-unchanged = geändert seit dem Spiel { $game }: nichts

main-check-button = Knopf

main-task-install = { $name } installieren
main-task-installs = { $n } { $n ->
    [one] Mod
   *[other] Mods
} installieren
main-task-updates = { $n } { $n ->
    [one] Mod
   *[other] Mods
} aktualisieren
main-task-undo = Rückgängig machen
main-task-changes = { $n } { $n ->
    [one] Änderung
   *[other] Änderungen
}
main-why-version = Das war für Spielversion { $was }, jetzt ist aber { $now } installiert. Schau in die Mod-Liste: Dort gibt es Updates für die neue Version.

main-play-after = Erst installiere ich, was in der Warteschlange ist, dann öffne ich den Launcher selbst.
main-play-after-set = Das Spiel öffnet sich von selbst, wenn alles drin ist. Klick noch mal, dann öffne ich es nicht.
main-game-named = Installation: { $game }
main-why-needed = „{ $name }“ wird jetzt gebraucht von: { $users }. Wenn du es trotzdem entfernen willst, drück in der Mod-Liste noch einmal „Entfernen“.

main-task-new-install = Installation „{ $name }“ erstellen

main-why-copies-before = Die Welt wurde davor nicht kopiert, deshalb habe ich danach nichts geändert.
main-why-undo-before = Die Änderung davor wurde nicht ganz rückgängig gemacht, deshalb fasse ich den Rest nicht an – sonst kommen die Dateien durcheinander. Nicht rückgängig gemacht: { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    }. Du kannst sie unter „{ history-title }“ noch einmal rückgängig machen.

main-task-key = Tastenbelegung ändern

main-task-distance = Sicht- und Simulationsweite ändern

main-task-move = Wechsel auf Minecraft { $mc }
main-task-copy-world = Kopie der Welt „{ $name }“
main-task-world-back = Welt „{ $name }“ aus der Kopie
main-worlds-stopped = Ich habe die Welten nicht aus den Kopien zurückgeholt: Erst muss alles andere zurück
