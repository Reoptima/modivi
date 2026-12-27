queue-more = Details
queue-go-on = Fortsetzen
    .tip = Ich mache den Rest und lade Angefangenes dort weiter, wo es stehen blieb.
queue-pause-tip = Ich halte die Arbeit an: Heruntergeladenes bleibt, und du kannst jederzeit fortsetzen – es geht dort weiter, wo es stehen blieb.
queue-line-reading = Ich prüfe das Spiel …
queue-line-pack = Ich schaue nach, was im Modpack steckt …
queue-line-getting = Lade { $first } herunter · { $mb }
queue-line-getting-two = Lade { $first } und { $second } herunter · { $mb }
queue-line-getting-more = Lade { $first } und { $n } weitere herunter · { $mb }
queue-line-mb = { $got } von { $size }
queue-line-parts = in Teilen
    .tip = „{ setup-parts }“ ist an: Downloads sind hier hängen geblieben, darum kommen die Dateien in kleinen Teilen. Das ist langsamer, kommt aber an. Ausschalten kannst du es unter „{ setup-title }“.
queue-line-doing = { $task } …
queue-line-checking = Ich prüfe, ob alles geklappt hat …
queue-line-pausing = Wird pausiert …
queue-line-paused = Pausiert: { $task }
queue-line-paused-mb = Pausiert: { $task } · { $mb }
queue-line-game = Schließ das Spiel, dann mache ich weiter: { $task }
queue-line-launcher = Schließ den Minecraft-Launcher, dann mache ich weiter: { $task }
queue-line-offline = Das Internet ist weg. Ich mache von selbst weiter, wenn es wieder da ist
queue-line-more = noch { $n } in der Warteschlange
queue-line-play = danach öffne ich das Spiel
queue-line-done = Fertig: { $task }
queue-line-failed = Hat nicht geklappt: { $n } von { $total }
queue-line-decide = { $n ->
    [1] Eine Aufgabe wartet auf deine Entscheidung
   *[other] Warten auf deine Entscheidung: { $n }
}
queue-title = Fortschritt
queue-decide = Du entscheidest
queue-now = Jetzt: { $task }
queue-now-paused = Pausiert: { $task }
queue-cancel-rest = Rest abbrechen
    .tip = Was schon installiert ist, bleibt; den Rest mache ich nicht. Rückgängig machen geht unter „{ history-title }“.
queue-next = Danach
queue-done = Fertig
queue-remove = Aus der Warteschlange entfernen
queue-button-named = { $button }: „{ $task }“
queue-parts = In Teilen laden
queue-pace-finding = Ich suche die passende Größe der Teile für dieses Netz.
queue-pace-small = Dieses Netz bricht lange Downloads ab, deshalb kommen Dateien in kleinen Teilen. Das ist langsamer, aber sie kommen an.
queue-pace-few = Das Netz bremst, wenn viele Teile gleichzeitig kommen, deshalb kommen weniger auf einmal. Das ist langsamer, aber sie kommen an.
queue-pace-usual = Das Netz funktioniert wie gewohnt: Die Teile sind groß, die Geschwindigkeit ist normal.
queue-undo = Rückgängig
queue-space = Speicherplatz
queue-stopped = angehalten
queue-stopped-left = angehalten, { $n } { $n ->
        [one] Änderung
       *[other] Änderungen
    } übrig
queue-in-game = in „{ $game }“
queue-files-wait = und { $n } weitere { $n ->
    [one] Datei wartet
   *[other] Dateien warten
}
queue-steps = Erledigt: { $done } von { $total }
queue-old-stay = Bis die neuen Versionen da sind, bleiben die alten: Das Spiel läuft wie vorher.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Trotzdem installieren
    .tip = Die neuen Dateien werden installiert, obwohl es damit dieses Problem gibt. Alles lässt sich später zurücknehmen.
queue-hint = Du kannst weiter installieren: Neues kommt in die Warteschlange. Alles lässt sich unter „{ history-title }“ rückgängig machen.
queue-paused-hint = In der Pause geht nichts verloren: Heruntergeladenes bleibt, „{ queue-go-on }“ macht dort weiter, wo es stehen blieb. Spielen kannst du solange: Die alten Versionen sind da.
queue-in-queue = In der Warteschlange
queue-getting-pct = Lade herunter, { $pct } %
queue-went = Fertig
queue-not-got = Fehlgeschlagen
queue-close = Noch ist nicht alles installiert
queue-close-state = Erledigt: { $done } von { $total }{ $more ->
    [0] .
   *[other] , und noch { $more } in der Warteschlange.
}
queue-close-note = Wenn du jetzt schließt, bleibt das Fertige. Den Rest bietet Modivi beim nächsten Öffnen an.
queue-close-beside = Das neue Spiel ist noch nicht fertig kopiert. Wenn du jetzt schließt, erscheint es nicht: Du müsstest es später noch einmal daneben installieren. Das alte Spiel ändert sich nicht.
queue-close-new = Die neue Installation ist noch nicht im Launcher. Wenn du jetzt schließt, erscheint sie nicht: Du müsstest das Modpack noch einmal installieren.
queue-close-wait = Warten
queue-close-now = Jetzt schließen
queue-left = Beim letzten Mal wurde nicht alles installiert
queue-left-note = Noch { $n } { $n ->
    [one] Änderung
   *[other] Änderungen
} übrig. Du kannst den Rest jetzt installieren.
queue-left-go = Rest installieren
queue-left-no = Nein, danke
queue-left-unmade = Die Installation „{ $name }“ gibt es noch nicht: Modivi wurde beim letzten Mal geschlossen, bevor sie fertig war.
queue-left-make = Installieren
queue-task-in = { $task } (für „{ $game }“)
queue-line-in = { $what } (für „{ $game }“)
queue-line-stopped = Angehalten: { $task }
queue-line-server = Halte den Server an, dann mache ich weiter: { $task }

queue-journal-error = Änderungen wurden vorgenommen, aber das normale Protokoll konnte nicht gespeichert werden. Prüfe die Kopie unter „{ history-title }“.

queue-line-copying = Kopiere die Welt „{ $world }“ · { $mb }
queue-line-copying-first = { $task }: kopiere „{ $world }“ · { $mb }
queue-line-putting = Hole die Welt „{ $world }“ zurück · { $mb }
queue-copies-first = Den Loader und die Mods ändere ich erst, wenn alle Kopien fertig und geprüft sind.
queue-pause-copies = Fertige Kopien bleiben, die unfertige beginne ich später von vorn.
queue-copies-beside = Das alte Spiel ändert sich dabei nicht: Ich nehme nur Kopien daraus.
queue-pause-beside = Das bisher Kopierte bleibt nicht: Später beginne ich mit dem Kopieren von vorn.
