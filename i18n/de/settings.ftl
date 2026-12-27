# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Einstellungen von „{ $name }“
settings-mod-about = Dieselben Einstellungen wie im Mod selbst. Alles Gespeicherte lässt sich unter „{ history-title }“ rückgängig machen.
settings-server-about = Einstellungsdateien auf dem Server. Alles Gespeicherte lässt sich unter „{ history-title }“ dieses Servers rückgängig machen.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Die Einstellungsdateien des Servers und seiner Mods. Kaputte stehen oben: Wegen ihnen startet der Server vielleicht nicht. Alles Gespeicherte lässt sich unter „{ history-title }“ dieses Servers rückgängig machen.
settings-shader-title = Shader „{ $name }“
settings-shader-about = Dieselben Einstellungen wie in Iris. Sie wirken, wenn das Spiel mit diesem Shader startet.
settings-all-title = Mod-Einstellungen
settings-all-about = Die Einstellungsdateien aller Mods und die Shader. Kaputte stehen oben: Wegen ihnen startet das Spiel vielleicht nicht.
settings-search = Einstellung suchen
settings-loading = Einstellungen werden gelesen …
settings-save = Speichern
    .tip = Zeigt zuerst, was sich ändert. Die alte Datei kommt in die Sicherung und lässt sich zurückholen.
settings-undo = Änderungen verwerfen
    .tip = Alles so zurückstellen, wie es jetzt in der Datei steht
settings-undo-ask = Änderungen verwerfen?
    .text = Alles wird wieder so, wie es jetzt in der Datei steht.
    .stay = Behalten
settings-changed = { $n ->
        [one] { $n } Einstellung geändert, noch nicht gespeichert
       *[other] { $n } Einstellungen geändert, noch nicht gespeichert
    }
settings-changed-some = Es gibt Änderungen, noch nicht gespeichert
settings-defaults = Zurücksetzen
    .tip = Alle Einstellungen des Shaders so setzen, wie sein Autor sie gedacht hat

settings-leave = Änderungen speichern?
    .text = Die Einstellungen wurden geändert, aber noch nicht gespeichert.
settings-leave-drop = Nicht speichern
settings-leave-stay = Bleiben

settings-check = Prüfe, was sich ändert
    .text = Ist alles richtig? Wenn sich etwas aus Versehen verstellt hat, klick daneben auf „Zurücksetzen“.
settings-check-warn = Passt ein Wert nicht, kann ein Mod oder Shader kaputtgehen und das Spiel startet vielleicht nicht. Dann lässt es sich unter „{ history-title }“ rückgängig machen.
settings-check-wait = Warte ein paar Sekunden und sieh dir die Liste an: Vielleicht hat sich etwas aus Versehen geändert
settings-check-back = Zurück zu den Einstellungen
    .tip = Noch nichts speichern
settings-check-keep = Zurücksetzen
    .tip = So lassen, wie es war: { $value }
settings-check-new = Neue Einstellung: { $value }
settings-check-gone = Aus der Datei entfernt, war: { $value }
settings-check-text-only = Text in „{ $file }“ geändert.

settings-none = Dieser Mod hat keine Einstellungsdateien, die Modivi ändern kann.
settings-nothing-found = Nichts gefunden.
settings-key-tip = In der Datei: { $key }
settings-tip-range = Möglich von { $from } bis { $to }
settings-tip-default = Standard: { $value }
settings-default = Standard
    .tip = Zurück auf den Wert, den der Mod vorsieht: { $value }
settings-on = an
settings-off = aus
settings-more = { $n } weitere zeigen
settings-as-text = Als Text
    .tip = Die ganze Datei so zeigen, wie sie geschrieben ist, und von Hand korrigieren
settings-as-list = Als Liste
settings-file-gone = Diese Datei gibt es noch nicht: Der Mod schreibt sie neu, wenn das Spiel startet.
settings-locked = Diese Datei ändert Modivi nicht: Ihre Buchstaben sind auf alte Art gespeichert und würden beim Speichern kaputtgehen.
settings-only-lists = Hier gibt es nur Listen. Sie lassen sich ändern, wenn man die Datei als Text öffnet.
settings-not-sure = Modivi versteht diese Datei nicht ganz: Sie lässt sich nur als Text ändern, und Modivi prüft sie nicht auf Fehler.
settings-text-ok = Keine Fehler
settings-text-bad = Fehler in Zeile { $line }: { $why }.

settings-broken-title = Diese Datei ist kaputt
settings-broken-text = Fehler in Zeile { $line }: { $why }. Solange die Datei so ist, startet das Spiel vielleicht nicht.
settings-back-good = Wiederherstellen
    .tip = Die letzte heile Kopie dieser Datei zurücklegen – Modivi hebt sie selbst auf
settings-reset = Zurücksetzen
    .tip = Die Datei in die Sicherung legen: Der Mod schreibt sie beim Spielstart neu, so wie gedacht.
settings-mend = Von Hand korrigieren

settings-why-empty = die Datei ist leer
settings-why-cut = die Datei hört zu früh auf, eine schließende Klammer fehlt
settings-why-quote = Anführungszeichen sind nicht geschlossen
settings-why-comment = ein Kommentar ist nicht geschlossen
settings-why-colon = nach dem Namen einer Einstellung fehlt der Doppelpunkt
settings-why-comma = zwischen Einstellungen fehlt ein Komma
settings-why-extra = nach dem Ende der Datei steht noch etwas
settings-why-odd = hier steht etwas Unverständliches

settings-shader-none = Dieser Shader hat keine eigenen Einstellungen.
settings-shader-main = Hauptseite
settings-shader-profile = Profil
    .tip = Fertige Einstellungs-Sets vom Autor des Shaders: von ganz schnell bis besonders schön
settings-shader-own = Benutzerdefiniert

# In place of the lists when there is nothing in them.
settings-all-empty = Noch keine Einstellungen. Mods legen ihre Einstellungsdateien an, wenn das Spiel mit ihnen läuft.
settings-all-broken = Kaputt
settings-all-mods = Mods
settings-all-shaders = Shader
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Dateien des Servers
settings-all-other = Andere Dateien
    .text = Diese Dateien ließen sich über ihren Namen keinem Mod zuordnen.
settings-all-files = { $n ->
        [one] { $n } Einstellungsdatei
       *[other] { $n } Einstellungsdateien
    }
settings-all-broken-pill = kaputt

settings-rejected = Dieser Wert passt nicht. Der bisherige Wert bleibt erhalten.

## File navigation, sources and external changes
settings-unread = Datei konnte nicht gelesen werden. { $why }
settings-shader-new = Beim Speichern wird die Datei erstellt.
settings-invalid = Prüfe Wert und Format.
settings-source-mod = Sprachdatei des Autors
settings-source-file = Kommentar in der Datei
settings-source-key = Modivi hat den Namen aus dem Schlüssel gebildet.
settings-source = Herkunft des Namens
settings-tip-text = Modivi-Tipp · Als Text siehst du die Datei mit deinen Änderungen.
settings-external = Datei geändert oder nicht verfügbar. Dein Entwurf bleibt in diesem Fenster.
settings-initial = Beim Öffnen
settings-on-disk = In der Datei
settings-draft = Entwurf
settings-compare = Versionen vergleichen
settings-take-disk = Meine Dateiänderungen verwerfen
settings-keep-mine = Meine Werte übertragen
settings-no-merge = Keine sichere Übernahme möglich. Kopiere vor dem Verwerfen den benötigten Text aus dem Entwurf.
settings-old-copy = Diese lesbare Kopie kann älter sein als die letzten Änderungen. Prüfe sie vor dem Ersetzen.
settings-files-changed = Geänderte Dateien · { $n }
settings-files-tip = Wähle im nächsten Schritt Dateien aus. Weitere Änderungen bleiben im Editor.
