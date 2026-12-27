sharing-title = Modpack teilen
sharing-about = Gib dein Modpack als Datei, als Bild oder über WLAN weiter – oder nimm das von jemand anderem.

sharing-give = Eigenes geben

sharing-take = Fremdes holen

sharing-picture = Modpack-Bild

sharing-picture-hint = Am einfachsten: Ich kopiere ein Bild – du fügst es in den Chat ein. Wer es bekommt, muss es nur kopieren und in Modivi „{ sharing-take-paste }“ oder { $keys } drücken. Ins Bild kommt nur, was es auf Modrinth gibt.

sharing-picture-make = Bild machen

sharing-wifi = Über WLAN – an einen Computer in der Nähe

sharing-wifi-hint = Wenn beide im selben WLAN sind. Alles wird übertragen, sogar Mods, die nicht von Modrinth sind. Auf dem anderen Computer öffnet man „Fremdes holen“ und „Über WLAN“.

sharing-wifi-start = Über WLAN teilen

sharing-file = Modpack-Datei

sharing-file-hint = Wer diese Datei bekommt, muss sie nur in Modivi unter „{ sharing-take }“ auswählen oder ins Fenster ziehen – dann hat er dieselben Mods, Ressourcenpakete und Shader. Die Datei öffnet sich auch in Prism und in der Modrinth App.

sharing-save = Alles in „Downloads“ speichern

sharing-pick = Auswählen, was hineinkommt …
    .tip = Nimm weg, was du nicht teilen willst, oder wähle nur das Nötige

sharing-list = Liste als Text

sharing-list-hint = Namen und Links – zum Abschicken in einem Chat.

sharing-copy = Liste kopieren

sharing-copied = Liste kopiert – füge sie in den Chat ein

sharing-server = Mods für den Server

sharing-server-hint = Ich lege nur das, was der Server braucht, in einen eigenen Ordner (ohne Minikarten, Shader und anderes „nur fürs Auge“) und schreibe dazu, welches Fabric darauf installiert werden muss.

sharing-server-make = Mods für den Server zusammenstellen
sharing-server-own = Server auf diesem Computer? Öffne „{ own_server-title }“
    .tip = Dort vergleicht Modivi die Mods des Servers selbst mit deinen und bringt sie in Ordnung

sharing-server-done = Mods für den Server zusammengestellt: { $folder }

sharing-server-failed = Das hat nicht geklappt: Die Mods für den Server konnten nicht zusammengestellt werden – { $error }

sharing-take-wifi = Über WLAN

sharing-take-wifi-hint = Wenn der Computer mit dem Modpack in der Nähe im selben WLAN ist und dort schon auf „Über WLAN teilen“ geklickt wurde.

sharing-take-wifi-find = Modpacks in der Nähe suchen

sharing-take-picture = Als Bild

sharing-take-picture-hint = Kopiere das Modpack-Bild aus dem Chat und drück „{ sharing-take-paste }“ (oder { $keys }). Ein Bild als Datei wählst du mit dem Knopf aus oder ziehst es in dieses Fenster.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Bild einfügen
    .tip = Ich nehme das Bild, das du kopiert hast, wie mit { $keys }, und zeige dir, was in diesem Modpack steckt.
sharing-take-picture-choose = Bild auswählen …

sharing-take-file = Als Datei

sharing-take-file-hint = Wähl die Modpack-Datei (.mrpack) mit dem Knopf aus oder zieh sie in dieses Fenster. Ich zeige dir erst, was sich ändert, und frage erst dann.
sharing-take-file-choose = Modpack-Datei auswählen …
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Ein Fenster zum Auswählen einer Datei öffnet sich, gleich im Ordner „Downloads“. Du kannst auch aus jedem anderen Ordner wählen.

sharing-pack-saving = Ich speichere das Modpack …

sharing-pack-saved = Modpack gespeichert: { $file }

sharing-pack-failed = Das hat nicht geklappt: Das Modpack ließ sich nicht speichern – { $error }

sharing-picture-name = Modpack für Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } Mod
       *[other] { $n } Mods
    }

sharing-picture-packs = { $n ->
        [one] { $n } Ressourcenpaket
       *[other] { $n } Ressourcenpakete
    }

sharing-picture-shaders = { $n } Shader

sharing-picture-how = Kopiere dieses Bild und drück in Modivi „{ sharing-take-paste }“ oder { $keys } – dann hast du dasselbe Modpack.

sharing-picture-left = { $n ->
        [1] Passt nicht ins Bild, weil es nicht auf Modrinth ist: { $names }. So eine Datei geht nur mit einer Modpack-Datei.
       *[other] Passen nicht ins Bild, weil sie nicht auf Modrinth sind ({ $n }): { $names }. Solche Dateien gehen nur mit einer Modpack-Datei.
    }

sharing-picture-copy = Bild kopieren

sharing-picture-save = In „Downloads“ speichern

sharing-picture-copied = Bild kopiert – füge es in den Chat ein ({ $keys })

sharing-picture-saved = Bild gespeichert: { $file }

sharing-picture-save-failed = Das hat nicht geklappt: Das Bild ließ sich nicht speichern – { $error }

sharing-picture-too-big = Das hat nicht geklappt: So viele Dateien passen nicht in ein Bild. Speichere lieber eine Modpack-Datei.

sharing-picture-empty = Das hat nicht geklappt: Keine der ausgewählten Dateien ist auf Modrinth.

sharing-give-title = Ich teile über WLAN

sharing-give-code = Modpack-Code

sharing-give-how = Auf dem anderen Computer öffnest du Modivi, dann „{ main-nav-more }“, „{ sharing-title }“, den Reiter „{ sharing-take }“ und „{ sharing-take-wifi }“. Dort ist dieses Modpack mit dem Code { $code }.

sharing-give-waiting = Ich warte, bis jemand das Modpack holt …

sharing-give-served = Abgegebene Dateien: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows fragt vielleicht, ob Modivi das Netzwerk nutzen darf. Klick auf „{ $allow }“ – sonst sehen andere Computer dich nicht.
    [macos] macOS fragt vielleicht, ob Modivi eingehende Verbindungen annehmen darf. Erlaube es – sonst sehen andere Computer dich nicht.
   *[other] Wenn auf dem Computer eine Firewall an ist, erlaube darin eingehende Verbindungen für Modivi – sonst sehen andere Computer dich nicht.
}
sharing-allow-access = Zugriff zulassen
sharing-cancel = Abbrechen

sharing-give-trouble = Andere Computer sehen dich nicht?

sharing-give-trouble-text = { $os ->
    [windows] Prüfe, ob ihr im selben WLAN seid und es kein Gastnetz ist. Wenn Windows nach dem Netzwerk gefragt hat und dort auf „{ $cancel }“ geklickt wurde, erlaube Modivi das Netzwerk in den Windows-Einstellungen: Such Modivi in der Liste und setz beide Häkchen. Dafür braucht man Administratorrechte auf diesem Computer.
    [macos] Prüfe, ob ihr im selben WLAN seid und es kein Gastnetz ist. Wenn macOS nach dem Netzwerk gefragt hat und die Verbindungen abgelehnt wurden, erlaube sie für Modivi in den Firewall-Einstellungen von macOS. Dafür braucht man Administratorrechte auf diesem Computer.
   *[other] Prüfe, ob ihr im selben WLAN seid und es kein Gastnetz ist. Wenn auf dem Computer eine Firewall an ist (zum Beispiel ufw oder firewalld), erlaube darin eingehende Verbindungen für Modivi.
}

sharing-give-settings = Windows-Einstellungen öffnen

sharing-give-stopped = Das Teilen über WLAN ist beendet: 15 Minuten lang hat niemand das Modpack geholt.

sharing-give-failed = Das hat nicht geklappt: Das Teilen über WLAN ließ sich nicht starten – { $error }

sharing-give-resume-title = Du hast ein Modpack über WLAN geteilt

sharing-give-resume = Modivi wurde geschlossen, während du ein Modpack geteilt hast. Nochmal teilen, damit es bis zum Ende geholt werden kann?

sharing-give-resume-ok = Nochmal teilen

sharing-give-resume-no = Nicht nötig

sharing-take-title = Modpacks in der Nähe

sharing-take-looking = Ich suche Modpacks in deinem WLAN …

sharing-take-none = Noch niemand da. Prüfe:

sharing-take-none-shared = Auf dem anderen Computer wurde „Über WLAN teilen“ angeklickt, und dort ist ein Code zu sehen.

sharing-take-none-network = Ihr seid im selben WLAN, und es ist kein Gastnetz.

sharing-take-none-allowed = Wenn dort gefragt wurde, ob Modivi das Netzwerk nutzen darf, musste das erlaubt werden.

sharing-take-found = Vergleiche den Code mit dem Bildschirm des anderen Computers und klick auf „Holen“.

sharing-take-other-game = Dieses Modpack ist für Minecraft { $theirs }, du hast { $mine }.

sharing-take-get = Holen

sharing-take-failed = Das hat nicht geklappt: Das Modpack ließ sich nicht holen – { $why }

sharing-take-unreachable = der andere Computer antwortet nicht. Vielleicht ist das Fenster zum Teilen dort schon zu? Versuch es noch einmal.

sharing-take-cut = die Verbindung ist abgebrochen. Versuch es noch einmal.

sharing-take-too-big = das Modpack ist zu groß.

sharing-take-listing = Ich hole die Liste …

sharing-take-unfinished = Nicht fertig: ein Modpack über WLAN, { $done } von { $total } Dateien sind da.

sharing-take-wrong = die Datei „{ $file }“ kam nicht so an, wie es in der Liste steht.

sharing-get-from-friend = Die Dateien kommen direkt vom anderen Computer – dafür braucht man kein Internet.

sharing-get-title = Ich hole ein Modpack über WLAN

sharing-get-step-list = Liste

sharing-get-step-files = Dateien

sharing-get-step-put = Installieren

sharing-get-step-check = Prüfen
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: erledigt
sharing-get-step-now = { $step }: läuft gerade

sharing-get-files = Dateien da: { $done } von { $total } ({ $size } von { $all })

sharing-get-now = Jetzt: { $file }

sharing-get-waiting = Der andere Computer ist gerade nicht zu sehen. Ich warte, bis das Teilen über WLAN dort wieder offen ist – alles, was schon da ist, bleibt.

sharing-get-later = Du kannst das Fenster und sogar Modivi schließen: Beim nächsten Mal mache ich an derselben Stelle weiter.

sharing-get-paused = Nicht fertig: { $done } von { $total } Dateien sind da. Weitermachen? Auf dem anderen Computer muss das Teilen über WLAN wieder geöffnet werden.

sharing-get-putting = Ich lege die Dateien an ihren Platz …

sharing-get-done = Fertig! Alle Dateien sind an ihrem Platz: { $n }.

sharing-get-missing = Nicht an ihrem Platz: { $n } – { $names }. Du kannst es nochmal versuchen.

sharing-get-continue = Weitermachen

sharing-get-cancel = Ganz abbrechen

sharing-pick-title = Was kommt ins Modpack

sharing-pick-hint = Nimm die Häkchen weg bei dem, was du nicht teilen willst – oder klick auf „{ windows-untick-all }“ und wähle nur das Nötige aus. Was die ausgewählten Mods zum Starten brauchen, lege ich selbst dazu.

sharing-pick-find = Suchen …

sharing-pick-mods = Mods ({ $n })

sharing-pick-libraries = Bibliotheken ({ $n })

sharing-pick-packs = Ressourcenpakete ({ $n })

sharing-pick-shaders = Shader ({ $n })

sharing-pick-needed = nötig für „{ $name }“

sharing-pick-strange = nicht von Modrinth: kommt ohne Häkchen an

sharing-pick-strange-picture = nicht von Modrinth: passt nicht in ein Bild

sharing-strangers = Nicht von Modrinth: { $names }. { $n ->
    [one] Dieser Mod kommt ohne Häkchen an, und wer ihn holt, entscheidet selbst, ob er ihn installiert.
   *[other] Diese Mods kommen ohne Häkchen an, und wer sie holt, entscheidet selbst, ob er sie installiert.
}

sharing-pick-save = In „Downloads“ speichern ({ $n })

sharing-pick-picture = Bild machen ({ $n })

sharing-pick-wifi = Über WLAN teilen ({ $n })


sharing-import-failed = Das hat nicht geklappt: Das Modpack ließ sich nicht öffnen – { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = diese Datei ist kein Bild oder lässt sich nicht öffnen

sharing-import = Das Modpack „{ $name }“ installieren?
    .ok = Installieren
    .nothing = Nichts zu installieren: Alles aus diesem Modpack hast du schon.
    .pick = Wähle aus, was du nehmen willst. Deine Mods, die nicht im Modpack sind, bleiben, wo sie sind.

sharing-world-card-hint = Eine Datei: deine Welt und die Mods, mit denen darin gespielt wurde.

sharing-world-card-button = Welt auswählen

sharing-world-take = Welt mit Mods

sharing-world-take-hint = Wähl die Weltdatei (.mrpack oder .zip) mit dem Knopf aus oder zieh sie in dieses Fenster. Die Welt erscheint unter „Einzelspieler“ neben deinen, deine Welten bleiben, wie sie sind.
sharing-world-take-choose = Weltdatei auswählen …

sharing-world-import = Die Welt „{ $world }“ mit Mods installieren?
    .alone = Die Welt „{ $world }“ installieren?

sharing-way-why-game = Das Modpack ist für „{ $theirs }“, du hast „{ $mine }“: Deshalb als eigene Installation. Dein Spiel und seine Welten bleiben, wie sie sind.
sharing-way-why-mods = „{ $game }“ hat schon eigene Mods, und das Modpack wurde ohne sie zusammengestellt: Deshalb als eigene Installation.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Wo der Ordner der neuen Installation hin soll

sharing-get-blocked = Vom Virenschutz blockierte Dateien: { $n }. Ich lade sie nicht erneut.

sharing-changed-pack = Wenn sich das Modpack geändert hat, brich die Übertragung ab und wähle es erneut aus.
