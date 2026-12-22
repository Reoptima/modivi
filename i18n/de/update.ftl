update-note = { $beta ->
        [0] Eine neue Version von Modivi ist da: { $version }
       *[other] Eine Beta-Version von Modivi ist da: { $version }
    }

update-note-open = Was ist neu
update-note-compact =
    { $note }
    { $button }

update-note-getting = Ich lade das neue Modivi herunter … { $percent } %

update-note-ready = Das neue Modivi ist heruntergeladen und geprüft

update-window = { $beta ->
        [0] Neue Version von Modivi: { $version }
       *[other] Neue Beta-Version von Modivi: { $version }
    }

update-window-have = Du hast gerade { $version }.

update-kicker = { $beta ->
        [0] Version { $version }
       *[other] Beta-Version { $version }
    }

update-news-none = Hier steht nicht, was sich geändert hat.

update-go = Aktualisieren
    .tip = Ich lade die neue Version von GitHub herunter, prüfe, ob sie vollständig ist, und setze sie an die Stelle dieser. Diese bleibt erhalten, bis die neue startet.

update-later = Später

update-page = Seite auf GitHub
    .tip = Diese Version auf der GitHub-Website öffnen

update-beta = Das ist eine Beta-Version: Sie ist fast fertig, hat aber manchmal Fehler. Wenn etwas kaputtgeht, kannst du die vorherige Version von GitHub herunterladen.

update-no-file = Für dein System gibt es hier keine fertige Datei. Du bekommst sie auf der Seite auf GitHub.

update-getting = { $done } von { $total } heruntergeladen

update-cancel = { common-stop }

update-ready = Fertig: Die neue Version ist an ihrem Platz und geprüft. Modivi jetzt neu starten?

update-ready-later = Wenn nicht jetzt: Die neue Version öffnet sich von selbst, wenn du Modivi das nächste Mal startest.

update-restart = Neu starten
    .busy = Warte, bis die Änderungen fertig sind

update-not-now = { update-later }

update-restarting = Ich öffne die neue Version …

update-failed = Aktualisieren hat nicht geklappt: { $error }

update-error-answer = GitHub hat etwas Unverständliches geantwortet

update-error-busy = GitHub bittet zu warten: Von diesem Computer kommen gerade zu viele Anfragen. Versuch es in einer Stunde noch einmal

update-error-sums = In dieser Version fehlt die Liste, mit der man die Datei prüft, und ohne Prüfung setze ich sie nicht ein

update-error-damaged = Die heruntergeladene Datei passt nicht zu der auf GitHub: Sie ist unterwegs beschädigt worden. Ich habe nichts geändert

update-error-folder = Ich darf in dem Ordner, in dem Modivi liegt, keine Dateien ändern. Lade die neue Version von der Seite auf GitHub herunter und lege sie an die Stelle dieser

update-error-start = Die neue Version ist nicht gestartet, deshalb habe ich die alte zurückgeholt

update-error-start-file = Die neue Version ist nicht gestartet. Die alte liegt hier: { $file }. Nimm „.old“ aus ihrem Namen, dann funktioniert sie wieder

update-done = Modivi hat sich aktualisiert: Du hast jetzt Version { $version }

update-news-kicker = Neu in { $version }

update-news-title = Was ist neu in Modivi

update-news-again = Diesen Artikel kannst du in den Einstellungen wieder öffnen.

update-news-ok = Verstanden

update-section = Aktualisierungen von Modivi

update-auto = Über neue Versionen von Modivi Bescheid sagen

update-auto-hint = Einmal am Tag frage ich bei GitHub, ob eine neue Version da ist. Herunterladen tue ich sie nur, wenn du selbst auf „Aktualisieren“ klickst.

update-betas = Auch Beta-Versionen von Modivi vorschlagen
update-betas-hint = Betas sind fast fertig, haben aber manchmal Fehler. Ohne das Häkchen schlage ich nur stabile Versionen vor.
update-betas-stays = Modivi bleibt auf dieser Beta-Version, bis eine neuere stabile Version da ist.

update-version = { $beta ->
        [0] Du hast Version { $version }.
       *[other] Du hast die Beta-Version { $version }.
    }

update-check = Jetzt prüfen
    .tip = Bei GitHub fragen, ob es eine neue Version gibt

update-found = { $beta ->
        [0] Version { $version } ist da – ansehen, was neu ist
       *[other] Beta-Version { $version } ist da – ansehen, was neu ist
    }

update-latest = Du hast die neueste Version.

update-latest-stable = Eine neuere stabile Version gibt es noch nicht.

update-news-open = Was ist neu in Version { $version }

update-check-failed = Prüfen hat nicht geklappt: { $error }
