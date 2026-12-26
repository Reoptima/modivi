no_window-title = Modivi wurde nicht geöffnet
no_window-text =
    Modivi konnte sein Fenster nicht öffnen. Meist liegt es an der Grafikkarte: Das Fenster wird mit OpenGL gezeichnet, und das kommt mit ihrem Treiber.

    1. Aktualisiere den Grafiktreiber (Intel, AMD oder NVIDIA).
    2. Wenn du aus der Ferne mit diesem Computer verbunden bist oder Modivi in einer virtuellen Maschine läuft, öffne es direkt am Computer.

    Fehlertext: { $error }

no_window-why = Das Fenster von Modivi wird mit OpenGL gezeichnet oder, wenn das nicht funktioniert, mit Direct3D. Beides kommt mit dem Grafiktreiber. Hier ist keins von beiden gestartet.
no_window-do-update = Aktualisiere den Grafiktreiber und starte den Computer neu. Den neuen Treiber gibt es auf der Webseite von { $maker }, für einen Laptop auch auf der seines Herstellers.
no_window-do-update-any = Aktualisiere den Grafiktreiber und starte den Computer neu. Den neuen Treiber gibt es auf der Webseite des Herstellers der Grafikkarte oder des Computers.
no_window-do-install = Für die Grafikkarte von { $maker } ist kein eigener Treiber installiert: Windows zeichnet mit einem einfachen, und dessen OpenGL ist zu alt. Installiere den Treiber von der Webseite von { $maker } und starte den Computer neu.
no_window-do-broken = Windows meldet, dass die Grafikkarte nicht funktioniert (Code { $code }). Der Grund steht im Geräte-Manager, in den Eigenschaften der Grafikkarte. Meistens hilft es, ihren Treiber neu zu installieren und den Computer neu zu starten.
no_window-do-remote = Du bist aus der Ferne mit diesem Computer verbunden, und dabei funktioniert OpenGL oft nicht. Öffne Modivi direkt am Computer.
no_window-do-machine = Modivi läuft in einer virtuellen Maschine ({ $machine }), und deren Grafikkarte bietet nicht das nötige OpenGL. Schalte in den Einstellungen der Maschine die 3D-Beschleunigung ein oder öffne Modivi auf einem gewöhnlichen Computer.
no_window-do-again = Jetzt antwortet OpenGL. Öffne Modivi noch einmal. Wenn das Fenster wieder nicht erscheint, aktualisiere den Grafiktreiber.
no_window-card = Grafikkarte: { $name }, Treiber { $version } vom { $day }.{ $month }.{ $year }
no_window-card-bare = Grafikkarte: { $name }
no_window-error = Windows-Fehler: { $said } ({ $call }, { $code })
no_window-error-none = Windows nennt keinen Grund ({ $call })
no_window-error-old = OpenGL hier: { $version }. Modivi braucht 2.0 oder neuer.
no_window-error-other = Fehlertext: { $error }
no_window-site = Webseite von { $maker } öffnen
no_window-copy = Kopieren
no_window-copied = Text kopiert.
