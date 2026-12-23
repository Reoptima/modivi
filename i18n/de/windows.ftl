

windows-undo = Rückgängig

windows-tick-all = Alle auswählen

windows-untick-all = Keine auswählen

windows-toast-done = Fertig

windows-toast-done-n = Fertig: { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    }

windows-toast-failed = { $line } (Änderungen insgesamt: { $n })

windows-toast-cancel = Zurücknehmen

windows-toast-undo-tip = Wieder wie vorher machen: Die Dateien warten in der Sicherung

windows-toast-hide = Ausblenden

windows-undo-title = Wieder wie vorher machen?

windows-undo-toast-note = Alles, was nach dieser Änderung dazugekommen ist, wird nicht gelöscht – es kommt in die Sicherung.

windows-news = Was neu ist:
windows-news-of = Was ist neu: { $name }
windows-news-fold = Was ist neu

windows-careful = Vorsicht

windows-peek-waiting = Ich prüfe, ob nach der Aktualisierung etwas kaputtgeht …

windows-peek-failed = Ich konnte nicht prüfen, was kaputtgehen würde: { $error }

windows-peek-fine = Geprüft: Nach dem, was die Mods selbst schreiben, geht nach der Aktualisierung nichts kaputt.

windows-peek-breaks = So steht es in den neuen Versionen selbst: Mit dem, was du installiert hast, startet das Spiel nicht.

windows-peek-after = Nach der Aktualisierung: { $problem }

windows-peek-update-too = „{ $name }“ gleich mit aktualisieren

windows-peek-hold = „{ $name }“ noch nicht aktualisieren
    .tip = Ich nehme das Häkchen weg. Du aktualisierst später, wenn passende Versionen der anderen Mods da sind

windows-peek-unread = Nicht alle neuen Versionen konnten gelesen werden: { $errors }

windows-kept = Bleibt, wie es ist ({ $n })

windows-close-launcher = Schließe vorher das Spiel und den Minecraft-Launcher.

windows-close-game = Das Spiel ist gerade offen: Alles kommt rein, sobald du es schließt. Wenn etwas schiefgeht, kannst du alles unter „{ history-title }“ rückgängig machen.
windows-back-anytime = Wenn etwas schiefgeht, kannst du alles unter „{ history-title }“ rückgängig machen.
windows-close-server = Halte vorher den Server an. Wenn etwas schiefgeht, kannst du alles unter „{ history-title }“ dieses Servers rückgängig machen.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [one] Einen Mod installieren, der nicht von Modrinth ist?
   *[other] Mods installieren, die nicht von Modrinth sind?
}
    .ok = Installieren
    .wait = Warte ein paar Sekunden und lies, was hier steht
    .text = Ein Mod ist ein Programm: Im Spiel kann er auf dem Computer alles tun, was jedes Programm tun kann. { $n ->
        [one] Diese Datei ist nicht von Modrinth, und Modivi hat nichts, womit es sie abgleichen könnte:
       *[other] Diese Dateien sind nicht von Modrinth, und Modivi hat nichts, womit es sie abgleichen könnte:
    }
    .trust = Installiere sie nur, wenn du der Person vertraust, von der { $n ->
        [one] sie kommt.
       *[other] sie kommen.
    }
    .antivirus = Bevor sie installiert werden, prüft der Virenschutz jede Datei.
    .antivirus-off = Der Virenschutz ist aus oder nicht vorhanden, darum kann er die Dateien nicht prüfen.
    .antivirus-none = Auf diesem Computer kann Modivi Dateien nicht mit einem Virenschutz prüfen.

windows-danger = { $n ->
    [one] Der Virenschutz hat einen gefährlichen Mod gefunden
   *[other] Der Virenschutz hat gefährliche Mods gefunden
}
    .text = { $n ->
        [one] Der Virenschutz hat einen Mod geprüft, der nicht von Modrinth ist, und etwas Gefährliches darin gefunden. Modivi hat ihn nicht installiert:
       *[other] Der Virenschutz hat Mods geprüft, die nicht von Modrinth sind, und etwas Gefährliches darin gefunden. Modivi hat sie nicht installiert:
    }
    .advice = Nimm besser keine weiteren Dateien von der Person, von der { $n ->
        [one] sie kam, und öffne diese Datei nicht selbst.
       *[other] sie kamen, und öffne diese Dateien nicht selbst.
    }
    .ok = Verstanden

windows-viewer-count = { $n } von { $all }

windows-viewer-next = Weiter
windows-toast-in = { $what } (in „{ $game }“)

windows-way-own = Als eigene Installation
    .tip = Eigener Ordner: eigene Mods, Einstellungen und Welten. Dein Spiel bleibt, wie es ist.
windows-way-add = Zu meinen Mods hinzufügen
    .tip = Die Mods des Pakets kommen zu deinen in „{ $game }“. Deine Mods bleiben.
windows-way-advice = empfohlen
windows-way-name = Name
windows-way-folder = Ordner
windows-way-other-folder = Anderer Ordner…
windows-way-mine = Meine Spieleinstellungen übernehmen: Steuerung, Sprache, Ton und Serverliste
windows-way-will = Was passiert
windows-way-will-install = Im Minecraft Launcher erscheint die Installation „{ $name }“ mit eigenem Spielordner.
windows-way-will-plain = Das Spiel selbst lädt der Launcher beim ersten Start herunter.
windows-way-will-loader = Modivi installiert dort { $loader } { $version } für Minecraft { $mc }. Das Spiel selbst lädt der Launcher beim ersten Start herunter.
windows-way-will-files = { $n ->
    [one] { $n } Datei des Pakets kommt
   *[other] { $n } Dateien des Pakets kommen
} in den Ordner.
windows-way-will-remove = Die ganze Installation kannst du in „{ games-title }“ entfernen: Nichts wird gelöscht, der Ordner kommt in die Sicherungen.
windows-way-line = •  { $line }
windows-way-what = Was übernehmen: { $n } von { $total }
windows-way-launcher = Schließe den Minecraft Launcher, falls er offen ist: Er schreibt seine Liste der Installationen neu.
windows-way-ok = Installation erstellen
windows-toast-show = Anzeigen
windows-way-where = Wo spielen
windows-way-official = { games-official }
windows-way-will-modrinth = Dieses Spiel hat die Modrinth App bei dir noch nicht installiert, deshalb öffnet sie das Paket selbst: Sie installiert das Spiel und macht sofort eine Installation daraus.
windows-way-will-theirs = { $launcher } lädt die Mods und das Spiel selbst herunter. Die neue Installation erscheint in „{ games-title }“, sobald du zu Modivi zurückkehrst; entfernt wird sie in { $launcher } selbst.
windows-way-open = In { $launcher } öffnen
windows-way-opened = { $launcher } öffnet sich mit dem Paket
windows-way-not-opened = { $launcher } konnte nicht geöffnet werden
windows-way-will-install-in = { $launcher } bekommt die Installation „{ $name }“.
windows-way-will-their-loader = { $loader } { $version } für Minecraft { $mc } und das Spiel selbst lädt { $launcher } beim ersten Start herunter.
windows-way-will-their-plain = Das Spiel selbst lädt { $launcher } beim ersten Start herunter.
windows-way-will-remove-in = Entfernen kannst du diese Installation in { $launcher } selbst.
windows-way-close = Schließe { $launcher }, falls er offen ist: Modivi trägt die neue Installation in seine Liste ein.
windows-way-will-their-ready = { $launcher } hat Minecraft { $mc } mit { $loader } { $version } schon: Die Installation ist sofort spielbereit.

windows-way-archive = Der Launcher öffnet das ganze Archiv, auch Mods von außerhalb von Modrinth. Modivi prüft sie nicht auf Viren. Öffne nur Pakete, denen du vertraust.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Erschienen { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Erschienen { $ago }](term-fresh), aber „{ $name }“ braucht sie
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Alle diese Aktualisierungen sind keinen Tag alt und deshalb ohne Häkchen. Du kannst bis morgen warten oder ankreuzen, was du brauchst.
       *[no] { $n } { $n ->
            [one] Aktualisierung ist
           *[other] Aktualisierungen sind
        } keinen Tag alt und deshalb ohne Häkchen. Brauchst du sie jetzt, setz es selbst.
    }
