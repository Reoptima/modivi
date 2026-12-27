# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Diese Welt liegt im Ordner eines anderen Spiels. Wähle dieses Spiel in Modivi, dann erscheinen hier ihre Kopien.

## A copy made now
copies_view-make = Welt jetzt kopieren
# "backups": the folder's own name, as it is.
copies_view-make-where = Eine Kopie ist eine einzige Datei im Ordner „backups“: Dort legt auch das Spiel selbst seine Kopien ab.
copies_view-make-game = Das Spiel ist geöffnet. Schließe es, dann lässt sich die Welt kopieren.
# $error: why, a small letter first.
copies_view-make-cannot = Kopieren geht nicht: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Braucht bis zu { $need }, auf der Festplatte sind { $free } frei.
copies_view-make-need = Braucht bis zu { $need }.
copies_view-make-go = Kopie machen
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Zu wenig Platz: { $need } werden gebraucht, auf der Festplatte sind { $free } frei. Mach noch { $lack } frei.

## While it goes. $got, $all: sizes
copies_view-waits = Ich fange an, sobald ich mit den anderen Aufgaben fertig bin
copies_view-paused = Die Arbeit ist pausiert
copies_view-paused-note = Ich fange an, wenn du dieses Fenster schließt und oben auf „{ queue-go-on }“ klickst.
copies_view-starts = Ich fange an …
copies_view-waits-game = Schließ das Spiel, dann fange ich an
copies_view-copying = Welt wird kopiert: { $got } von { $all }
copies_view-copying-note = Du kannst dieses Fenster schließen: Die Kopie wird von selbst fertig. Öffne das Spiel noch nicht, sonst wird das Kopieren gestoppt.
copies_view-checking = Ich prüfe, ob die Kopie vollständig ist
copies_view-putting = Welt wird zurückgeholt: { $got } von { $all }
copies_view-putting-note = Du kannst dieses Fenster schließen: Die Welt kommt von selbst zurück. Öffne das Spiel noch nicht, sonst bleibt sie so, wie sie jetzt ist.

## The copies there are
copies_view-reading = Ich sehe nach, welche Kopien es gibt …
# A number stands after it.
copies_view-list = Kopien dieser Welt
copies_view-none = Noch keine. Kopien, die im Spiel selbst gemacht wurden, erscheinen auch hier.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Heute, { $time }
        [1] Gestern, { $time }
       *[other] { $when }
    }
copies_view-broken = Die Datei ist beschädigt oder nicht zu Ende geschrieben: Daraus lässt sich die Welt nicht zurückholen
copies_view-folder = Datei der Kopie zeigen
# For a screen reader: which copy the button is of.
copies_view-folder-name = Datei der Kopie zeigen: { $when }
copies_view-back = Zurückholen …
copies_view-back-name = Welt aus der Kopie zurückholen: { $when }
copies_view-drop = Kopie löschen
copies_view-drop-name = Kopie löschen: { $when }
copies_view-note = Mehrere Kopien auf einmal, auch von anderen Welten, löschst du in der gemeinsamen Liste.
    .link = Liste öffnen

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Welt „{ $world }“ aus der Kopie zurückholen?
copies_view-ask-now = Jetzt
copies_view-ask-then = Danach
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Gespielt heute um { $time }
        [1] Gespielt gestern um { $time }
       *[other] Gespielt am { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Wie heute um { $time }
        [1] Wie gestern um { $time }
       *[other] Wie am { $when }
    }
copies_view-ask-lost = Alles, was nach dem { $when } in der Welt gemacht wurde, verschwindet daraus: neue Bauten, Gegenstände, erkundetes Land.
copies_view-ask-same = Die Welt hat sich seitdem nicht geändert: Sie ist jetzt genauso wie in der Kopie.
copies_view-ask-backup = Die jetzige Welt kommt als Ganzes in die Sicherung. Wenn du es dir anders überlegst, hol sie unter „{ history-title }“ zurück.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = Die Welt ist nicht im Spiel
copies_view-ask-appears = Die Welt erscheint wieder in der Weltenliste des Spiels. Wenn du es dir anders überlegst, mach das unter „{ history-title }“ rückgängig.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = Die Kopie stammt aus Minecraft { $mc }, das Spiel ist jetzt { $now }. Öffne diese Welt in { $mc }: Eine ältere Version öffnet sie mit Verlusten oder gar nicht.
copies_view-ask-older = Die Kopie stammt aus Minecraft { $mc }, das Spiel ist jetzt { $now }. Wenn du die Welt öffnest, wandelt das Spiel sie für { $now } um. Die Kopie selbst ändert sich nicht.
copies_view-ask-stays = Die Kopie bleibt, wo sie ist, und lässt sich noch einmal verwenden.
copies_view-ask-room = Auf der Festplatte werden { $need } gebraucht, { $free } sind frei.
copies_view-ask-close = Schließe vorher das Spiel.
copies_view-ask-go = Welt zurückholen
