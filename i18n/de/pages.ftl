pages-remove = Entfernen

pages-switch-on = Einschalten
    .tip = Wieder einschalten. Die Datei ist nicht weg – sie funktioniert einfach wieder.

pages-switch-off = Ausschalten
    .tip = Ausschalten, ohne die Datei zu löschen. Wieder einschalten kannst du mit demselben Schalter.

pages-other-versions = Andere Versionen

pages-update = Aktualisieren{ $tag }

pages-new-version-tip = Neue Version: { $version }

pages-try-off-tip = Ich schalte ihn aus, ohne ihn zu löschen. Ist der Absturz weg, lag es an ihm. Mit einem Klick schaltest du ihn wieder ein.

pages-pill-off = ausgeschaltet

pages-pill-gone = von Modrinth entfernt

pages-pill-unknown = nicht von Modrinth

pages-opens-in-browser = Öffnet sich im Browser

pages-tab-mods = Mods

pages-tab-mods-about = Mods bringen Neues ins Spiel. Klick auf einen Mod, dann öffnet sich seine Seite mit Bildern und Beschreibung.

pages-tab-libraries = Bibliotheken

pages-tab-libraries-about = Bibliotheken: Sie bringen selbst nichts Neues, aber ohne sie funktionieren andere Mods nicht.

pages-tab-packs = Ressourcenpakete

pages-tab-packs-about = Sie ändern Bilder und Sounds. Die, die gerade im Spiel eingeschaltet sind, haben rechts einen grünen Schalter.

pages-tab-shaders = Shader

pages-tab-shaders-about = Sie machen schönes Licht und Schatten (der Mod Iris wird gebraucht). Eingeschaltet kann nur einer sein.

pages-tab-datapacks = Datenpakete

pages-tab-datapacks-about = Sie leben in den Welten – jede Welt hat ihre eigenen. Eingeschaltet werden sie im Spiel selbst (beim Erstellen einer Welt oder mit dem Befehl /datapack).

pages-tab-crashes-about = Ich werte die Absturzberichte aus: was kaputtgegangen ist, welche Mods beteiligt sind und was du probieren kannst. Gleiche Abstürze sind zusammengefasst.

pages-tab-upgrade = Neue Spielversion

pages-tab-upgrade-about = Willst du Minecraft aktualisieren? Prüfe vorher, welche Mods es schon für die neue Version gibt – und wenn du bereit bist, wechsle mit einem Klick.

pages-state-errors = Das Spiel startet vielleicht nicht

pages-state-errors-text = Es gibt { $n } { $n ->
        [one] Problem
       *[other] Probleme
    }. { $how ->
        [all] { $n ->
            [1] Rechts daneben steht ein Knopf, der es behebt.
           *[other] Bei jedem steht rechts ein Knopf, der es behebt.
        }
        [off] Bei jedem steht rechts ein Knopf. Was Modivi nicht selbst beheben kann, schaltet der Knopf aus: Der Mod bleibt da, und du kannst ihn wieder einschalten.
       *[some] Wo rechts ein Knopf steht, behebt er das Problem. Bei den anderen steht im Problem selbst, was zu tun ist.
    }

pages-state-crashed = Das Spiel ist kürzlich abgestürzt

pages-state-crashed-text = Schau bei „Abstürze“ nach: Dort steht, was kaputtgegangen ist, wer beteiligt ist und was du probieren kannst.

pages-state-warns = Es gibt etwas zu verbessern

pages-state-warns-text = { $how ->
        [some] Das Spiel startet wahrscheinlich, aber manches solltest du besser beheben.
       *[other] Das Spiel startet wahrscheinlich, aber manches solltest du besser beheben: Bei jedem Problem unten gibt es einen Knopf.
    }
pages-off-tip = Das kann Modivi nicht selbst beheben. Der Mod wird ausgeschaltet, die Datei bleibt da: Mit seinem Schalter unter „{ main-nav-build }“ schaltest du ihn wieder ein.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Spiel nicht gefunden
pages-state-missing-text = Wähle im Launcher eine Minecraft-Version und starte sie mindestens einmal.
pages-state-ok = Alles bereit zum Spielen

pages-state-ok-text = Das Spiel sollte ohne Überraschungen starten.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Es startet das normale Minecraft: Die Mods bleiben im Ordner und wirken nicht.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Keine beschädigten Dateien. Was Mods für Minecraft 1.12 und älter fehlt, weiß Modivi nicht: In den Mods selbst steht es nicht immer.

pages-home-play = Spielen

pages-home-play-anyway = Trotzdem spielen

pages-home-fix-all = Alles beheben
    .tip = Ich behebe die Probleme, soweit möglich. Festgehaltene Mods und Änderungen in der Warteschlange überspringe ich.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Beheben

pages-home-crash-look = Absturz ansehen

pages-home-todo = Was zu tun ist

pages-home-crash = Das Spiel ist am { $when } abgestürzt
    .text = Die Auswertung ist schon fertig: was kaputtgegangen ist und was du probieren kannst.
    .button = Ansehen

pages-ups-new = Neue Versionen sind da: { $n }
    .text = Vor dem Aktualisieren prüfe ich, welche davon zu den anderen Mods passen.
    .button = Prüfen und aktualisieren
pages-ups-can = { $kind ->
        [mods] { $n ->
            [one] { $n } Mod kann aktualisiert werden
           *[other] { $n } Mods können aktualisiert werden
        }
        [packs] { $n ->
            [one] { $n } Ressourcenpaket kann aktualisiert werden
           *[other] { $n } Ressourcenpakete können aktualisiert werden
        }
        [shaders] { $n ->
            [one] { $n } Shader kann aktualisiert werden
           *[other] { $n } Shader können aktualisiert werden
        }
        [datapacks] { $n ->
            [one] { $n } Datenpaket kann aktualisiert werden
           *[other] { $n } Datenpakete können aktualisiert werden
        }
       *[files] { $n ->
            [one] { $n } Datei kann aktualisiert werden
           *[other] { $n } Dateien können aktualisiert werden
        }
    }
    .text = { $held ->
        [0] Du musst nicht. Vor dem Aktualisieren zeige ich dir, was neu ist.
        [one] { $held } weitere neue Version passt noch nicht zu den anderen Mods.
       *[other] { $held } weitere neue Versionen passen noch nicht zu den anderen Mods.
    }
    .button = { $n } aktualisieren
pages-ups-held = Neue Versionen, die noch nicht passen: { $n }
    .text = Sie funktionieren nicht mit deinen anderen Mods. Wenn etwas Neues erscheint, prüfe ich wieder.
    .button = Warum?
    .tip = Ich zeige dir, welche Mods im Weg sind und was du tun kannst
pages-ups-look = Ansehen
pages-held = Die neue Version passt noch nicht
    .tip = Version { $version } funktioniert nicht mit deinen anderen Mods. Klick, und ich zeige dir, warum.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $n } von { $all } { $all ->
        [one] Aktualisierung
       *[other] Aktualisierungen
    } ausgewählt
    .text = Vor dem Aktualisieren zeige ich dir, was neu ist.
    .button = Ausgewählte aktualisieren ({ $n })

pages-home-worlds = Deine Welten
    .about = Jede Welt weiß, welche Mods sie braucht
    .folder = Weltordner: „{ $folder }“

pages-home-played = Gespielt { $when }

pages-home-world-open = Bearbeiten / prüfen
pages-home-world-ok = Alle Mods sind da
    .tip = Alle Mods, mit denen in dieser Welt gespielt wurde, sind installiert und eingeschaltet.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Braucht Mods
    .tip = Geh nicht ohne Mods in diese Welt: Alles von ihnen geht dort verloren. Wähle zuerst oben eine Spielversion mit Mods.

pages-home-world-lacking = { $n ->
        [one] Es fehlt { $n } Mod
       *[other] Es fehlen { $n } Mods
    }
    .tip = Geh noch nicht in diese Welt: Alles von diesen Mods geht dort verloren. Gebraucht werden: { $names }. Der Knopf, der das behebt, ist weiter oben bei „Was zu tun ist“.

pages-home-last = { $what } – { $when }

pages-home-undo = Rückgängig
    .tip = Alles wieder wie vorher machen. Vorher zeige ich dir, was genau zurückkommt.

pages-home-history = Ganzer Verlauf

pages-build-about = Alles, was im Spiel { $game } steckt

pages-build-add = Neues hinzufügen
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod aus Datei …
    .tip = Ich installiere deinen eigenen Mod aus einer .jar-Datei – zum Beispiel einer von der Seite des Autors. Erst prüfe ich ihn, dann frage ich. Du kannst die Datei auch ins Fenster ziehen.
pages-build-file-pack = Ressourcenpaket aus Datei …
    .tip = Ich installiere ein Ressourcenpaket aus einer .zip-Datei – zum Beispiel einer von der Seite des Autors. Deine Datei bleibt, wo sie ist. Du kannst die Datei auch ins Fenster ziehen.
pages-build-file-shader = Shader aus Datei …
    .tip = Ich installiere einen Shader aus einer .zip-Datei – zum Beispiel einer von der Seite des Autors. Deine Datei bleibt, wo sie ist. Du kannst die Datei auch ins Fenster ziehen.

pages-show-updates-n = Mit Aktualisierungen · { $n }

pages-update-all = Alles aktualisieren ({ $n })
    .tip = Ich aktualisiere die aktiven Dateien in diesem Tab. Zuerst zeige ich dir die Neuerungen.

pages-libraries-fold = Bibliotheken · { $n }
    .show = Zeigen
    .hide = Verstecken

pages-notes = Nur zur Info: Du musst nichts tun

pages-notes-hint = Setz Häkchen bei allem, was du entfernen willst: Es gehen auch mehrere auf einmal

pages-notes-unused = Überflüssige Bibliotheken
    .count = { $n } überflüssige { $n ->
        [one] Bibliothek
       *[other] Bibliotheken
    }
    .why = Sie sind für andere Mods da, aber im Moment benutzt sie keiner. Du kannst sie entfernen.

pages-notes-unknown = Mods, die nicht von Modrinth sind
    .count = { $n } { $n ->
        [one] Mod
       *[other] Mods
    } nicht von Modrinth
    .why = Hast du sie selbst heruntergeladen – von CurseForge, GitHub oder der Seite des Entwicklers? Dann ist alles in Ordnung. Wenn du nicht weißt, woher sie sind, entferne sie lieber.

pages-notes-old = Lange nicht aktualisiert
    .count = { $n } lange nicht aktualisiert
    .why = Solange sie laufen, ist alles gut. Wenn nicht mehr, hilft der Knopf „{ care-similar }“, Ersatz zu finden.

pages-notes-rest = Sonstiges
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] Hinweis
           *[other] Hinweise
        }
       *[no] und noch { $n }
    }

pages-notes-years = Vor mehr als { $years ->
        [1] einem Jahr
       *[other] { $years } Jahren
    }

pages-notes-archived = Die Entwickler arbeiten nicht mehr daran

pages-notes-folder = Ordner „{ $folder }“ im Ordner „{ $mods }“
    .why = Darin { $n ->
        [one] liegt { $n } Mod
       *[other] liegen { $n } Mods
    }: Das Spiel lädt keine Mods aus Unterordnern

pages-notes-loader = { $loader } { $version } ist da
    .why = Du hast { $have }.{ $how ->
        [launcher] {" "}Eingebaut wird sie vom Programm { $launcher }: Du kannst sie in den Einstellungen der Instanz aktualisieren.
        [own] {" "}Diese Spielversion wurde anscheinend von Hand eingerichtet, deshalb ändert Modivi sie nicht: Der Installer legt eine neue daneben an, ohne die Ergänzungen.
       *[here] {""}
    } Du musst nicht aktualisieren, aber manche neuen Mods brauchen die neue Version

pages-notes-format = { $kind ->
        [data] Datenpaket der Welt „{ $world }“ für eine andere Spielversion: Es funktioniert vielleicht nicht. Gerade ausgeschaltet
       *[pack] Für eine andere Spielversion: Manche Bilder sehen vielleicht falsch aus. Gerade ausgeschaltet
    }

pages-notes-over = Ersetzt { $n } { $n ->
        [one] Bild
       *[other] Bilder
    } aus „{ $other }“. Das ist normal – so funktionieren Pakete

pages-notes-server = Nur für Server: Im normalen Spiel tut er nichts
pages-notes-clash = Funktioniert zusammen mit „{ $other }“ vielleicht nicht gut – so schreibt es der Entwickler von einem der beiden
pages-notes-stray = Liegt im Ordner „{ $folder }“. Das Spiel braucht diese Datei nicht, und sie stört auch nicht
pages-notes-gone = Im Spiel eingeschaltet, aber die Datei fehlt. Beim Start nimmt das Spiel es selbst aus der Liste

pages-notes-similar-tip = Ich öffne die Seite des Mods dort, wo ähnliche Mods stehen

pages-remove-tip = { $n ->
    [1] Die Datei wird nicht gelöscht – du kannst sie unter „{ history-title }“ zurückholen
   *[other] Die Dateien werden nicht gelöscht – du kannst sie unter „{ history-title }“ zurückholen
}

pages-issue-mod-page = Website des Mods

pages-issue-mod-page-tip = Ich öffne im Browser die Webseite, die in der Mod-Datei selbst steht:
    { $url }

pages-issue-loader-site = { $loader }-Seite

pages-issue-loader-site-tip = Ich öffne im Browser die { $loader }-Seite. Lade dort den Installer herunter, starte ihn und wähle { $place ->
        [server] { common-install-server } und dann den Ordner dieses Servers. Der Installer warnt, dass er nicht leer ist: Das ist in Ordnung
       *[game] { common-install-client }
    }. Deine Mods bleiben, wo sie sind.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Ich öffne im Browser die { $loader }-Seite. Lade dort den Installer herunter und starte ihn: Die neue Version erscheint im Launcher neben dieser. Deine Mods bleiben, wo sie sind.
    { $url }

pages-search-hint = { $tab ->
    [packs] In Ressourcenpaketen suchen ({ $keys })
    [shaders] In Shadern suchen ({ $keys })
    [datapacks] In Datenpaketen suchen ({ $keys })
   *[mods] In Mods suchen ({ $keys })
}
pages-found = { $shown } von { $all } angezeigt
pages-found-layout = { $shown } von { $all } angezeigt. Sieht aus, als wäre eine andere Tastaturbelegung an gewesen – ich suche „{ $query }“.

pages-show-all = Alle

pages-show-updates = Mit Aktualisierungen

pages-show-off = Ausgeschaltete

pages-show-unknown = Nicht von Modrinth

pages-mismatch = Ein Mod braucht eine andere Minecraft-Version.
pages-clash = Zwei Mods funktionieren nicht zusammen.
pages-separate = Normales Update. Das Problem mit { $name } bleibt bestehen.
pages-problems = Mit Problemen
pages-no-problems = Keine Probleme gefunden
pages-sort-problems = Probleme zuerst
pages-review = Prüfen
pages-later = Hat Zeit
pages-sort-name = Nach Name

pages-sort-newest = Neue zuerst

pages-sort-biggest = Große zuerst
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Ansicht

pages-view-list = Einfach als Liste

pages-view-series = Serien und Erweiterungen

pages-view-authors = Nach Entwicklern

pages-view-categories = Nach Kategorien

pages-bulk-hint = – mit Häkchen kannst du gleich mehrere ein-, ausschalten oder aktualisieren

pages-bulk-update = Aktualisieren ({ $n })

pages-empty-none = { $tab ->
    [packs] Noch keine Ressourcenpakete
    [shaders] Noch keine Shader
    [datapacks] Noch keine Datenpakete
   *[mods] Noch keine Mods
}
pages-empty-find = { $tab ->
    [packs] Ressourcenpakete finden
    [shaders] Shader finden
    [datapacks] Datenpakete finden
   *[mods] Mods finden
}
pages-empty-found = { $tab ->
    [packs] Kein Ressourcenpaket passt zu „{ $query }“
    [shaders] Kein Shader passt zu „{ $query }“
    [datapacks] Kein Datenpaket passt zu „{ $query }“
   *[mods] Kein Mod passt zu „{ $query }“
}
    .text = Prüfe, wie es geschrieben ist, oder suche Neues auf Modrinth.
pages-empty-found-in = { $tab ->
    [packs] Unter „{ $filter }“ passt kein Ressourcenpaket zu „{ $query }“
    [shaders] Unter „{ $filter }“ passt kein Shader zu „{ $query }“
    [datapacks] Unter „{ $filter }“ passt kein Datenpaket zu „{ $query }“
   *[mods] Unter „{ $filter }“ passt kein Mod zu „{ $query }“
}
pages-empty-show = { $show ->
    [updates] Keine Aktualisierungen: hier ist alles aktuell
    [off] Nichts ausgeschaltet: hier ist alles eingeschaltet
   *[unknown] Hier ist alles von Modrinth
}
pages-empty-show-all = Alle zeigen
pages-empty-all = { $tab ->
    [packs] In allen Ressourcenpaketen suchen ({ $n })
    [shaders] In allen Shadern suchen ({ $n })
    [datapacks] In allen Datenpaketen suchen ({ $n })
   *[mods] In allen Mods suchen ({ $n })
}
pages-empty-clear = Suche leeren
pages-empty-catalog = Auf Modrinth nach „{ $query }“ suchen

pages-group-world = Welt „{ $name }“

pages-group-series = Serie „{ $name }“

pages-group-addons = „{ $name }“ und Erweiterungen

pages-group-other-authors = Andere Entwickler

pages-group-no-category = Ohne Kategorie

pages-group-alone = Für sich allein

pages-row-spare = überflüssige Kopie: Daneben ist { $version } installiert – das Spiel nimmt nur eine
pages-row-not-mod = sieht nicht wie ein Mod aus – das Spiel lädt ihn nicht
pages-row-not-mod-why = sieht nicht wie ein Mod aus – das Spiel lädt ihn nicht ({ $why })

pages-row-unused = im Moment braucht ihn keiner

pages-row-needed = nötig für: { $names }

pages-row-remove-tip = Ich lege ihn in die Sicherung – du kannst ihn unter „{ history-title }“ zurückholen
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = Keine Abstürze

pages-crashes-none-text = Wenn das Spiel abstürzt, steht hier, was kaputtgegangen ist, welche Mods beteiligt sind und was du probieren kannst.

pages-crashes-calm = Im Moment ist alles ruhig

pages-crashes-calm-text = Die letzten Abstürze kamen nicht wieder. Unten steht, was damals passiert ist, für alle Fälle.

pages-crashes-fresh = Das Spiel ist kürzlich abgestürzt: { $n } { $n ->
        [one] Ursache
       *[other] Ursachen
    }

pages-crashes-fresh-text = Gleiche Abstürze sind zusammengefasst. Bei jedem steht: was kaputtgegangen ist, welche Mods beteiligt sind und was du probieren kannst.

pages-crashes-old = Alte Abstürze – nicht wiedergekommen ({ $n })
pages-crashes-new = Das Spiel ist abgestürzt. Was kaputtgegangen ist und was du probieren kannst, steht bei „{ main-nav-crashes }“.
pages-crashes-new-startup = Das Spiel ist nicht gestartet. Warum und was du tun kannst, steht bei „{ main-nav-crashes }“.

pages-crash-report = Das Spiel ist abgestürzt{ $n ->
        [1] {""}
       *[other] {" "}({ $n } Mal)
    }

pages-crash-startup = Das Spiel ist nicht gestartet{ $n ->
        [1] {""}
       *[other] {" "}({ $n } Mal)
    }

pages-crash-driver = Der Grafikkartentreiber ist abgestürzt{ $n ->
        [1] {""}
       *[other] {" "}({ $n } Mal)
    }

pages-crash-memory-out = Dem Computer ging der Speicher aus{ $n ->
        [1] {""}
       *[other] {" "}({ $n } Mal)
    }

pages-crash-open-log = Protokoll öffnen

pages-crash-open-report = Bericht öffnen

pages-crash-open-tip = Öffnet sich im Editor

pages-crash-open-gz-tip = Ich zeige die Datei im Ordner: Sie ist gepackt

pages-crash-where = Hier ist es kaputtgegangen: { $kind ->
        [block] Block
        [mob] Kreatur
        [item] Gegenstand
       *[picture] Bild
    } „{ $name }“

pages-crash-suspects = Wer beteiligt ist

pages-crash-pack = Ressourcenpaket: Es ändert das, woran das Spiel kaputtgegangen ist, und war damals eingeschaltet

pages-crash-pack-off-tip = Ich schalte das Paket in den Spieleinstellungen aus. Mit einem Klick schaltest du es wieder ein.

pages-crash-calm = Danach hast du noch { $n } Mal gespielt, und der Absturz kam nicht wieder.

pages-crash-after = Die Abstürze begannen nach Änderungen { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}und { $rest } weitere
    }. Wenn vorher alles funktioniert hat, mach sie rückgängig.

pages-crash-undo = Rückgängig machen

pages-crash-changed-since = Nach diesem Absturz hast du schon Mods geändert ({ $ago }). Starte das Spiel und prüfe, ob er wiederkommt.

pages-crash-later = Danach ist das Spiel gestartet, aber es gab noch kein Spiel, in dem du eine Welt betreten und in Ruhe wieder verlassen hast. Sobald es eins gibt, wandert der Absturz zu den alten.

pages-crash-came-back = Dieser Absturz war schon weg und ist dann wiedergekommen.

pages-crash-details = Details
pages-crash-hide = Von der Startseite ausblenden
pages-crash-show = Auf der Startseite anzeigen
pages-crash-started = Das Spiel ist danach erfolgreich gestartet.

pages-crash-shaders = Shader während der Abstürze: { $list }

pages-crash-shaders-off = ausgeschaltet

pages-crash-memory = Das Spiel hatte bis zu { $memory } Speicher

pages-crash-mib = MB

pages-crash-times = Wann: { $list }

pages-changed-none = Seit dem letzten Spiel ohne Absturz ({ $calm }) wurden Mods und Ressourcenpakete nicht geändert.

pages-changed-head = Was sich seit dem letzten Spiel ohne Absturz geändert hat ({ $calm })

pages-changed-pack-on = Ressourcenpaket „{ $name }“ eingeschaltet

pages-changed-pack-off = Ressourcenpaket „{ $name }“ ausgeschaltet

pages-changed-added-mod = Mod „{ $name }“ { $version } hinzugefügt

pages-changed-added-library = Bibliothek „{ $name }“ { $version } hinzugefügt

pages-changed-removed-mod = Mod „{ $name }“ entfernt

pages-changed-removed-library = Bibliothek „{ $name }“ entfernt

pages-changed-version = „{ $name }“: war Version { $then }, jetzt { $now }

pages-changed-suspect = er ist auch am Absturz beteiligt

pages-changed-versions-tip = Du kannst zur früheren Version { $version } zurückgehen

pages-changed-more = und { $n } weitere { $n ->
        [one] Änderung
       *[other] Änderungen
    }

pages-tip-memory = { $gb } GB einstellen

pages-tip-memory-tip = Ich ändere den Speicher in deiner Installation im Launcher. Du kannst es unter „{ history-title }“ rückgängig machen.

pages-tip-copy-path = Pfad kopieren

pages-tip-copied = Kopiert

pages-tip-graphics = Grafikeinstellungen

pages-tip-graphics-tip = Die Windows-Grafikeinstellungen öffnen sich

pages-tip-versions-tip = Eine andere Version dieses Mods installieren

pages-tip-cleanup-tip = Wie viel Platz was braucht, und Altes löschen

pages-why-named = der Mod-Loader hat ihn genannt

pages-why-owner = { $kind ->
        [block] das ist sein Block
        [mob] das ist seine Kreatur
        [item] das ist sein Gegenstand
        [picture] das ist sein Bild
       *[other] das gehört zu ihm
    }

pages-why-code = sein Code lief, als der Fehler passierte

pages-why-mixin = er hat seinen Code dort ins Spiel eingebaut, wo es kaputtgegangen ist

pages-why-engine = fast alle Fehler laufen durch ihn – er selbst ist selten schuld

pages-why-gone = ist jetzt nicht installiert

pages-why-updated = seitdem aktualisiert: war { $then }, jetzt { $now }

pages-authors-looking = Ich suche, ob die Entwickler des Mods von diesem Fehler wissen …

pages-authors-search = Bei den Entwicklern des Mods suchen

pages-authors-search-tip = Ich suche ähnliche Fehlermeldungen auf der GitHub-Seite des Mods

pages-authors-error = Das hat nicht geklappt: Die Suche bei den Entwicklern ging schief – { $error }

pages-authors-none = Bei den Entwicklern des Mods habe ich keine ähnlichen Meldungen gefunden.

pages-authors-open = Fehlerseite des Mods öffnen

pages-authors-open-tip = Dort kannst du den Entwicklern vom Absturz erzählen

pages-authors-known = Die Entwickler des Mods kennen diesen Fehler

pages-authors-alike = Bei den Entwicklern gibt es etwas Ähnliches – vielleicht ist es das

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] noch nicht behoben
        [fixed] als behoben markiert: eine neue Version des Mods hilft
       *[closed] ohne Behebung geschlossen
    } · aktualisiert { $when }

pages-settings-mod-tip = Die Einstellungen dieses Mods – dieselben wie im Mod selbst

pages-settings-shader-tip = Die Einstellungen dieses Shaders – dieselben wie in Iris

pages-one-shader = Wähle einen Shader. Nur einer kann gleichzeitig aktiv sein.

pages-fix-wait = Die Änderungen sind schon in der Warteschlange oder die Mod-Versionen sind festgehalten.
