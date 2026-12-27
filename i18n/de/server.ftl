server-title = Server prüfen

server-about = Ich frage die Server aus deiner Liste im Spiel („Mehrspieler“) und den, dessen Adresse du eingibst – genauso, wie das Spiel selbst sie fragt. Und nur, solange dieses Fenster offen ist.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Serveradresse
    .hint = Serveradresse: play.example.org oder 192.168.1.5
    .check = Prüfen

server-empty = Im Spiel gibt es noch keine Server.

server-empty-how = Gib oben eine Adresse ein oder füge den Server im Spiel selbst hinzu: Drück „Mehrspieler“ und dann „Server hinzufügen“. Drück danach hier „{ common-check-again }“.

server-asking = Frage den Server …

server-again = { common-check-again }
    .tip = Alle Server noch einmal fragen. Die Serverliste lese ich auch neu.

server-verdict-in = Lässt dich rein

server-verdict-version = Version passt

server-verdict-maybe = Lässt dich evtl. nicht rein

server-verdict-out = Lässt dich nicht rein

server-verdict-gone = Antwortet nicht

server-no-name = Diese Adresse gibt es nicht. Prüf, ob sie im Spiel richtig eingetragen ist.

server-closed = Der Server antwortet nicht: Er ist aus, oder er hat eine andere Adresse oder einen anderen [Port](term-port).

server-silent = Unter dieser Adresse ist etwas, aber es antwortet nicht wie ein Minecraft-Server.

server-same-game = Dieselbe Spielversion: { $version }.
    .named = Dieselbe Spielversion: { $version } ({ $server }).

server-other-game = Auf dem Server läuft { $theirs }, bei dir { $mine }. Das Spiel sagt dann „Inkompatible Version!“: Du brauchst dieselbe Version wie der Server.
    .unnamed = Auf dem Server läuft eine andere Spielversion, bei dir { $mine }. Das Spiel sagt dann „Inkompatible Version!“: Du brauchst dieselbe Version wie der Server.

server-players = Es spielen: { $online } von { $max }.
    .only = Es spielen: { $online }.
    .hidden = Wie viele spielen, sagt der Server nicht.

server-players-names = Es spielen: { $online } von { $max } – { $names }.
    .only = Es spielen: { $online } – { $names }.

server-full = Der Server ist voll: Er lässt dich rein, sobald jemand geht.

server-other-loader = Auf dem Server sind Mods für { $theirs }, bei dir { $mine }: Mit solchen Mods kommst du nicht rein.

server-mods-none = Auf dem Server gibt es keine Mods, die auch das Spiel braucht.

server-mods-same = Du hast alle Mods des Servers, in denselben Versionen ({ $n }).

server-mods-missing = Dir fehlen Mods, die der Server hat ({ $n }): { $names }.

server-get = Fehlendes installieren ({ $n })
    .tip = Ich suche diese Mods auf Modrinth, in derselben Version wie auf dem Server, und frage dich, was installiert werden soll.

server-get-looking = Suche auf Modrinth …
server-refused = Letztes Mal hat der Server dich nicht reingelassen: { $n } { $n ->
        [one] Mod hat
       *[other] Mods haben
    } gefehlt
server-refused-get = Installieren
    .tip = Diese Mods auf Modrinth für dein Spiel suchen und fragen, was installiert werden soll

server-mod-other = { $name }: auf dem Server { $theirs }, bei dir { $ours }.

server-mod-versions = Andere Versionen
    .tip = Alle Versionen dieses Mods: Du kannst die vom Server installieren.

server-mods-cut = Der Server hat nicht die ganze Modliste geschickt: Sie ist zu lang. Geprüft habe ich, was angekommen ist.

server-neoforge = Der Server läuft mit NeoForge: Welche Mods er hat, sagt er vorher nicht. Ich habe nur die Spielversion geprüft. Die Modliste steht meist auf der Website des Servers, oder sein Betreiber hat sie.

server-no-mods = Der Server sagt nicht, welche Mods er hat: So machen es normale Server und Fabric-Server. Ich habe nur die Spielversion geprüft. Die Modliste steht meist auf der Website des Servers, oder sein Betreiber hat sie.

server-ms = Antwortzeit: { $ms } ms

server-get-title = Mods für den Server „{ $server }“ installieren?
    .ok = Installieren

server-get-note = Ich nehme Mods nur von Modrinth und prüfe jede Datei.

server-group-same = Hast du nicht – dieselbe Version wie auf dem Server von Modrinth herunterladen

server-group-near = Diese Version gibt es auf Modrinth nicht – eine andere installieren? Damit lässt dich der Server vielleicht nicht rein.
server-group-newest = Fehlten für den Server: die neueste Version für dein Spiel

server-get-line = { $name } { $version }

server-near-line = { $name }: auf dem Server { $theirs }, auf Modrinth gibt es { $ours }

server-get-not-found = Auf Modrinth für dein Spiel nicht gefunden ({ $n }): { $names }. Frag den Betreiber des Servers, woher du sie bekommst: Viele Server haben eine eigene Modpack-Datei. Wenn du gerade kein Internet hast, versuch es später noch mal.

server-get-none = Ich habe diese Mods auf Modrinth für dein Spiel nicht gefunden. Frag den Betreiber des Servers nach seiner Modpack-Datei.
