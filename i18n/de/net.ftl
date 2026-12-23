net-link-report = Fehler melden

net-link-wiki = Wiki

net-link-donate = Den Entwickler unterstützen

net-gb = { $gb } GB

net-gb-tenths = { $whole },{ $tenth } GB

net-installed = Installiert: { $files }

net-dep-failed = {" "}(etwas, das dafür nötig ist, konnte nicht installiert werden – { $error })
net-from-fabric = { $name } (von der Fabric-Website)

net-already = Ist schon installiert

net-installed-unchecked = Installiert: { $name }. Der Virenschutz hat nicht geantwortet, darum konnte diese Datei nicht geprüft werden.

net-backed-up = In die Sicherung verschoben: { $name }

net-updated = Aktualisiert: { $name }, Version { $version }

net-disabled = Ausgeschaltet: { $name }
net-enabled = Eingeschaltet: { $name }

net-restored = Zurückgeholt wie vorher: { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }

net-wrote = Einstellungen geschrieben: { $file }

net-loader-updated = { $loader } ist jetzt auf { $version }

net-launcher-switched = Der Launcher ist jetzt auf Minecraft { $mc } umgestellt ({ $loader } { $version })

net-memory-set = Das Spiel darf jetzt bis zu { $gb } GB Arbeitsspeicher nehmen

net-failed = Fehler

net-loader-no-profile = { $loader } hat keine Versionsbeschreibung geschickt

net-loader-by-hand = { $loader } lässt sich nur mit dem eigenen Installer von der { $loader }-Seite installieren
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = { $loader } ließ sich nicht in diese Version einbauen: Ihre Datei ist anders aufgebaut als die des Installers, und es ist unklar, was man darin ändern darf. Nichts darin wurde geändert. Eine gewöhnliche Version daneben legt der Installer von der { $loader }-Seite an.

net-no-launcher-profile = im Launcher gibt es kein Profil mit Version { $version }

net-no-version = auf Modrinth gibt es keine Version für { $loader } { $mc }

net-no-version-plain = auf Modrinth gibt es keine Version für das Spiel { $mc } ohne Mods

net-no-version-any = auf Modrinth gibt es keine Version für das Spiel { $mc }

net-no-files = diese Version hat keine Dateien

net-odd-path = seltsamer Pfad

net-suspicious-link = verdächtiger Link: { $url }

net-odd-name = seltsamer Dateiname: { $file }

net-danger = der Virenschutz hat in „{ $file }“ eine Gefahr gefunden, darum wurde dieser Mod nicht installiert

net-github-wait = GitHub bittet, eine Minute zu warten: zu viele Suchen hintereinander

net-read-enough = genug gelesen

net-no-ranges = der Server gibt die Datei nicht in Teilen her

net-before-start = vor dem Anfang der Datei

net-no-size = Größe unbekannt

net-unreadable = konnte nicht gelesen werden

net-file-failed = { $name }: { $why }
net-why-offline = das Internet ist weg. „Wiederholen“ macht dort weiter, wo es abgebrochen ist.
net-why-broke = die Verbindung ist dreimal abgebrochen. „Wiederholen“ macht dort weiter, wo es abgebrochen ist.
net-why-broke-parts = die Verbindung ist dreimal abgebrochen. „{ queue-parts }“ macht dort weiter, wo es abgebrochen ist.
net-why-down = { $site } antwortet gerade nicht. Versuch es in ein paar Minuten noch mal.
net-why-closed = { $site } lässt dieses Netzwerk nicht rein.
net-why-gone = diese Datei gibt es auf { $site } nicht mehr.
net-why-spoilt = die Datei kam zweimal beschädigt an.
net-why-full = auf der Festplatte ist nicht genug Platz.
net-why-denied = keine Berechtigung, in den Spielordner zu schreiben.
net-why-locked = ein anderes Programm benutzt die Datei – wahrscheinlich das Spiel oder der Launcher.
net-why-stopped = angehalten.
net-say-net = keine Verbindung zu { $site }. Prüf das Internet.
net-say-down = { $site } antwortet gerade nicht. Versuch es in ein paar Minuten noch mal.
net-say-closed = { $site } lässt dieses Netzwerk nicht rein.
net-say-busy = { $site } bittet, eine Minute zu warten: zu viele Anfragen hintereinander.
net-say-old = { $site } antwortet dieser Modivi-Version nicht mehr. Aktualisiere Modivi.
net-say-clock = es lässt sich nicht prüfen, ob das { $site } ist: Die Uhr des Computers geht wohl falsch. Heute ist dort der { $day }.{ $month }.{ $year }. Prüf Datum und Uhrzeit.
net-say-swapped = etwas zwischen Modivi und { $site } ersetzt die Verbindung: meist ein Virenscanner oder das Netzwerk in der Schule oder bei der Arbeit. Versuch es in einem anderen Netzwerk.
net-say-gone = bei { $site } gibt es das nicht: Vielleicht wurde es entfernt.
net-say-odd = { $site } hat etwas Unverständliches geantwortet. Versuch es etwas später noch mal.

net-install-made = Im Minecraft Launcher gibt es jetzt die Installation „{ $name }“
net-install-there = Die Installation „{ $name }“ ist schon im Minecraft Launcher
net-install-removed = Installation „{ $name }“ entfernt: Ihr Ordner ist in den Sicherungen von Modivi
net-install-gone = Im Minecraft Launcher gibt es keine Installation „{ $name }“
net-install-open = Schließe zuerst das Spiel in der Installation „{ $name }“
net-install-made-in = { $launcher } hat eine neue Installation „{ $name }“
net-install-folder = Der Ordner „{ $path }“ ist schon belegt: Gib der Installation einen anderen Namen
net-install-unsafe = Den Ordner „{ $path }“ räumt Modivi nicht als Ganzes weg: Er ist nicht der Ordner eines einzelnen Spiels. Entferne die Installation im Minecraft Launcher selbst und räume den Ordner selbst auf

net-settings-stale = Die Einstellungen in „{ $file }“ haben sich geändert. Ich habe sie so gelassen. Öffne die Einstellungen erneut.

# Old queued settings write without the original fingerprint.
net-settings-legacy = Dieser alte Auftrag enthält keine Ausgangsversion. Öffne die Einstellungen erneut und wiederhole die Änderung.
