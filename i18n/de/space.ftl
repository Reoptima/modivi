# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

space-title = Speicherplatz
space-tile = Wie viel deine Welten, Mods und Caches brauchen, und was sich freigeben lässt.
space-about = Was im Spielordner Platz braucht, und was davon ohne Verlust weg kann.
space-counted = Gezählt { $when }
space-counting = Zähle …
space-again = Neu zählen
    .tip = Alle Ordner neu lesen, nicht nur die, in denen sich etwas geändert hat
space-first = Ich zähle, was wie viel braucht. Warten musst du nicht: Das läuft im Hintergrund.
space-folder = Spielordner – { $size }
space-everything = Mit den Spielen anderer Launcher – { $size }
space-reveal = Im Ordner zeigen

space-group-worlds = Welten
space-group-caches = Caches und Daten von Mods
space-group-build = Mods, Ressourcenpakete und Einstellungen
space-group-game = Dateien von Spiel und Launcher
space-group-yours = Screenshots, Karten und Aufnahmen
space-group-logs = Protokolle und Absturzberichte
space-group-modivi = Daten von Modivi
space-group-other = Anderes

space-label-needed = fürs Spiel nötig
    .tip = Ohne das starten das Spiel oder die Mods nicht.
space-label-regen = entsteht von selbst neu
    .tip = Der Mod oder das Programm legt es neu an, wenn es gebraucht wird. So schreibt es der Mod selbst.
space-label-leftover = Rest eines entfernten Mods
    .tip = Der Mod, der das braucht, ist nicht mehr in diesem Spiel.
space-label-old = alt
    .tip = Alte Dateien, die nicht mehr gebraucht werden.
space-label-yours = dein Eigenes
    .tip = Welten, Screenshots und Karten. Sie entstehen nicht von selbst neu, deshalb stehen sie nicht unter „{ space-free-title }“.

space-what-world =
    .tip = Die Welt ohne Caches von Mods: Gelände, Spieler, Gegenstände. Klicke auf „Mehr“, um zu sehen, was darin ist.
space-what-mods = Mods
    .tip = Der Ordner mods: die Mods dieses Spiels.
space-what-packs = Ressourcenpakete
    .tip = Der Ordner resourcepacks.
space-what-shaders = Shader
    .tip = Der Ordner shaderpacks.
space-what-config = Einstellungen der Mods
    .tip = Der Ordner config: die Einstellungen der Mods.
space-what-versions = Spielversionen
    .tip = Das Spiel selbst, für jede Version, die der Launcher installiert hat.
space-what-libraries = Bibliotheken
    .tip = Teile des Spiels und des Mod-Loaders, die der Launcher herunterlädt.
space-what-assets = Klänge und Sprachen des Spiels
    .tip = Der Ordner assets: Klänge, Musik und Sprachen aller Spielversionen. Der Launcher lädt sie herunter.
space-what-runtime = Java für das Spiel
    .tip = Das Java, das der Launcher zum Starten des Spiels heruntergeladen hat.
space-what-launcher = Dateien des Launchers
    .tip = Protokolle, Einstellungen und temporäre Dateien des Minecraft-Launchers selbst (bin, webcache2). Was davon von selbst neu entsteht, ist nicht bekannt.
space-what-screenshots = Screenshots
    .tip = Bilder, die du im Spiel gemacht hast (F2).
space-what-xaero-map = Karte von Xaero's World Map
    .tip = Die Karte der Orte, an denen du warst, in Welten und auf Servern. Das ist kein Cache: Von selbst entsteht sie nicht neu.
space-what-xaero-points = Wegpunkte von Xaero's Minimap
    .tip = Wegpunkte auf der Minikarte: Haus, Mine, Portale.
space-what-journeymap = Karte von JourneyMap
    .tip = Die Karte der Orte, an denen du warst, mit ihren Wegpunkten. Von selbst entsteht sie nicht neu.
space-what-logs = Protokolle des Spiels
    .tip = Was das Spiel beim letzten Start über sich geschrieben hat.
space-what-old-logs = Alte Protokolle des Spiels
    .tip = Gepackte Protokolle früherer Starts (Dateien .log.gz).
    .after = Die Protokolle früherer Starts gehen weg. Neue schreibt das Spiel selbst.
space-what-crashes = Absturzberichte
    .tip = Die letzten 10 Berichte: Sie zeigen, warum sich das Spiel geschlossen hat.
space-what-old-crashes = Alte Absturzberichte
    .tip = Alle Absturzberichte außer den letzten 10.
    .after = Die letzten 10 Berichte bleiben.
space-what-backups = Kopien für „{ history-title }“
    .tip = Hierhin legt Modivi ersetzte und entfernte Dateien, damit jede Änderung rückgängig gemacht werden kann.
space-what-old-backups = Kopien älter als ein Monat
    .tip = Kopien von Dateien aus Änderungen, die mehr als einen Monat her sind.
    .after = Diese Änderungen lassen sich unter „{ history-title }“ nicht mehr rückgängig machen.
space-what-icons = Mod-Symbole
    .tip = Ein Vorrat an Bildern für die Mod-Liste.
    .after = Die Symbole werden neu heruntergeladen, wenn sie gebraucht werden.
space-what-modivi = Der Rest von Modivi
    .tip = Was sich Modivi über Mods und Welten merkt, um schneller zu prüfen.
space-what-voxy = Voxy: fernes Gelände
    .tip = Voxy speichert hier das ferne Gelände dieser Welt, um es weit über die normale Sichtweite hinaus zu zeichnen.
    .after = Voxy baut es von selbst neu auf: um dich herum, während du spielst, und die ganze Welt auf einmal mit dem Befehl /voxy import current in dieser Welt.
space-what-voxy-servers = Voxy: fernes Gelände von Servern
    .tip = Voxy speichert hier das ferne Gelände der Server, auf denen du gespielt hast.
    .after = Das ferne Gelände der Server geht weg. Es kommt wieder, wenn du dort spielst.
space-what-vss = { $name }: Geländevorrat
    .tip = Der Mod bereitet hier fernes Gelände im Voraus vor, um es schneller zu zeigen. Der Mod schreibt selbst, dass das abgeleitete Daten sind, die man immer gefahrlos löschen kann.
    .after = Der Mod baut den Vorrat neu auf, wenn er gebraucht wird.
space-what-vss-client = { $name }: Daten des Mods
    .tip = Was der Mod von Servern heruntergeladen hat, und seine eigenen Arbeitsdateien.
space-what-dh = Distant Horizons: fernes Gelände
    .tip = Distant Horizons speichert hier das ferne Gelände dieser Welt.
    .after = Wenn Distant Horizons im Spiel ist, baut es das von selbst neu auf.
space-what-dh-servers = Distant Horizons: fernes Gelände von Servern
    .tip = Distant Horizons speichert hier das ferne Gelände der Server, auf denen du gespielt hast.
    .after = Das ferne Gelände der Server geht weg. Es kommt wieder, wo du erneut hingehst.
space-what-bobby = Bobby: Gelände von Servern
    .tip = Bobby merkt sich das Gelände, das ein Server geschickt hat, um weiter zu sehen, als der Server erlaubt.
    .after = Das gemerkte Gelände geht weg. Bobby merkt es sich neu, wenn du dort spielst.
space-what-fabric = Fabric: Kopien verschachtelter Mods
    .tip = Bei jedem Start legt Fabric hier Mods ab, die in anderen Mods stecken. Alte Kopien bleiben liegen.
    .after = Fabric legt die nötigen Kopien beim nächsten Spielstart wieder ab.
space-what-mixin = Mixin: Kopien zur Fehlersuche
    .tip = Kopien des geänderten Spielcodes, um Fehler zu finden. Mixin löscht sie bei jedem Start selbst.
    .after = Nichts geht verloren: Das sind nur Kopien zur Fehlersuche.
space-what-recordings = { $name }: Aufnahmen
    .tip = Aufnahmen vom Spiel oder von Stimmen, die du gemacht hast. Sie entstehen nicht von selbst neu, deshalb bietet Modivi nie an, sie zu löschen.
space-what-replay-cache = ReplayMod: Dateien zum Anschauen
    .tip = ReplayMod bereitet hier Aufnahmen zum Anschauen vor und räumt sie nach einer Woche selbst weg.
    .after = ReplayMod bereitet sie neu vor, wenn du eine Aufnahme öffnest.
space-what-world-backups = Kopien von Welten
    .tip = Kopien von Welten, die das Spiel oder ein Mod für Kopien gemacht hat. Wenn mit einer Welt etwas passiert, kann man sie aus einer Kopie zurückholen. Überflüssige kann man löschen.
space-what-web-map = { $name }: Karte für den Browser
    .tip = Bilder der Weltkarte, die der Mod malt, damit man sie im Browser ansehen kann. Der Mod malt sie von selbst neu, aber das kann Stunden dauern, deshalb bietet Modivi nicht an, sie zu löschen.
space-what-voxelmap = Karte von VoxelMap
    .tip = Die Karte der Orte, an denen du auf Servern warst. Von selbst entsteht sie nicht neu.
space-what-schematics = Baupläne
    .tip = Baupläne von Litematica und Create. Sie gehören dir: Von selbst entstehen sie nicht neu.
space-what-farsight = Farsight: Gelände von Servern
    .tip = Farsight merkt sich das Gelände, das ein Server geschickt hat, um weiter zu sehen.
    .after = Das gemerkte Gelände verschwindet. Farsight merkt es sich wieder, wenn du dort spielst.
space-what-essential =
    .tip = Dateien des Mods Essential: meist das, was er heruntergeladen hat, aber dort liegt auch seine Anmeldung bei Konten. Modivi rührt sie nicht an.
space-what-block-log = Protokoll der Blockänderungen
    .tip = Ledger schreibt auf, wer welchen Block gesetzt oder abgebaut hat, damit man es zurücknehmen kann. Das Protokoll entsteht nicht von selbst neu.
space-what-other =
    .tip = Diesen Ordner kennt Modivi nicht. Seine Größe wird gezeigt; was darin ist, siehst du dir besser selbst an.
space-what-loose = Dateien im Spielordner
    .tip = Die Einstellungen des Spiels (options.txt), die Serverliste und andere Dateien direkt im Spielordner.
space-what-terrain = Gelände: { $dim }
    .tip = Blöcke, Kreaturen und Bauwerke. Das ist die Welt selbst.
space-what-players = Spieler
    .tip = Gegenstände, Fortschritte und Statistiken der Spieler dieser Welt.
space-what-world-data = Daten der Welt
    .tip = Karten, Überfälle, Daten von Mods und anderes, was die Welt über sich speichert.
space-what-datapacks = Datenpakete
    .tip = Die Datenpakete dieser Welt.
space-what-world-rest = Der Rest
    .tip = Die übrigen Dateien der Welt: ihr Bild, ihre Einstellungen und Ordner von Mods.
space-after-leftover = Der Mod, der das gebraucht hat, ist nicht im Spiel. Wenn du ihn wieder installierst, legt er es neu an.
space-dim-overworld = Oberwelt
space-dim-nether = Nether
space-dim-end = Das Ende
space-in-world = in der Welt „{ $name }“
space-in-world-full = { $what } in der Welt „{ $name }“
space-world-open = Mehr
    .tip = Das Fenster der Welt öffnen: was darin Platz braucht und was sich freigeben lässt

space-free-title = Lässt sich freigeben
space-free-hint = Nur was von selbst neu entsteht, was entfernte Mods hinterlassen haben, und alte Dateien. Hake an, was weg soll.
space-free-button = { $size } freigeben
space-free-none = Nichts freizugeben: Es gibt keine Caches, die von selbst neu entstehen, keine Reste entfernter Mods und keine alten Dateien.

space-ask = { $size } endgültig löschen?
    .text = Das kommt nicht in „{ history-title }“: Rückgängig machen geht nicht.
space-ask-go = { common-delete-forever }
space-ask-wait = Warte ein paar Sekunden und sieh nach, was weggeht
space-ask-game = Schließe zuerst das Spiel
    .text = Solange das Spiel offen ist, sind diese Dateien belegt. Der Knopf wird frei, sobald das Spiel geschlossen ist.
space-ask-setting = Eine Einstellung von { $name } ändern?
    .text = Die alte Einstellungsdatei bleibt unter „{ history-title }“: Man kann sie zurückholen.
    .ok = Ändern
space-ask-row = { $setting }: { $then }
space-ask-was = Jetzt: { $was }
space-freed = { $size } freigegeben
space-locked = Das hat nicht geklappt: Die Dateien zum Löschen sind belegt. Schließe das Spiel und versuche es noch einmal.
space-not-batch = Das ist keine Kopie aus „{ history-title }“: Ich lösche es nicht.

space-hint-land = { $name } erzeugt neues Gelände bis zu { $chunks } { $chunks ->
        [one] Chunk
       *[other] Chunks
    } um den Spieler. Das Gelände solcher Welten braucht schon { $size }.
    .more = So schreibt es der Mod selbst in seinen Einstellungen: Dadurch wachsen die Dateien der Welt. Das schon erzeugte Gelände bleibt, was du auch wählst.
space-hint-store = { $name } hält einen Vorrat an fernem Gelände ohne Grenze: jetzt { $size }.
    .more = Der Mod schreibt, dass so ein Vorrat so groß werden kann wie die Welt selbst. Das ist fertiges fernes Gelände: Du kannst es oben löschen, und der Mod baut es neu auf.
space-hint-store-cap = { $name } hält einen Vorrat an fernem Gelände bis { $cap }: jetzt { $size }.
space-hint-gen = { $name } baut das ferne Bild für Voxy bis zu { $chunks } { $chunks ->
        [one] Chunk
       *[other] Chunks
    } um den Spieler. Das Bild von Voxy braucht in allen Welten schon { $size }.
    .more = Dabei erzeugt der Mod keine [Chunks](term-chunk) der Welt, so schreibt er selbst: Nur der Ordner von Voxy wächst.
    .ticket = Er baut es über die normalen [Chunks](term-chunk) des Spiels, speichert sie aber nicht in der Welt: Nur der Ordner von Voxy wächst.
space-hint-detail = { $name } baut einen detaillierten Ring aus fernem Gelände, { $chunks } { $chunks ->
        [one] Chunk
       *[other] Chunks
    } breit. Das Bild von Voxy braucht in allen Welten schon { $size }.
    .more = Der Mod schreibt, dass so ein Ring für je 100 [Chunks](term-chunk) Breite einige Gigabyte brauchen kann.
space-hint-set = Einstellen: { $value }
space-hint-tune = Einstellungen des Mods öffnen
    .tip = Diese Einstellung unter allen Einstellungen des Mods finden
space-hint-file = Einstellungsdatei zeigen
space-value-chunks = { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
space-value-land-off = Nicht erzeugen
space-value-store-off = Vorrat ausschalten
space-value-gen-off = Nicht bauen
space-value-ring-off = Ohne Ring
space-value-unlimited = Ohne Grenze
space-value-cap = Bis { $size }
space-gb = { $n } GB
space-value-now = { $value }, jetzt
space-about-now = So ist es jetzt.
space-about-land-off = Es wird kein neues Gelände erzeugt. In der Ferne zeigt { $name } nur das Gelände, das es in der Welt schon gibt.
space-about-land = Gelände wird bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } ringsum erzeugt, das sind { $blocks } { $blocks ->
        [one] Block
       *[other] Blöcke
    } in jede Richtung.
space-about-gen = Das Bild wird bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } ringsum gebaut, das sind { $blocks } { $blocks ->
        [one] Block
       *[other] Blöcke
    } in jede Richtung.
space-about-less = Die Fläche ist { $k } { $k ->
        [one] Mal
       *[other] Mal
    } kleiner als jetzt: Es geht weniger Platz drauf.
space-about-more = Die Fläche ist { $k } { $k ->
        [one] Mal
       *[other] Mal
    } größer als jetzt: Es geht mehr Platz drauf.
space-about-bit-less = Die Fläche ist etwas kleiner als jetzt.
space-about-bit-more = Die Fläche ist etwas größer als jetzt.
space-about-voxy-same = So weit, wie Voxy zeichnet.
space-about-voxy-far = Voxy zeichnet nur bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }: Was weiter weg liegt, braucht Platz, wird aber nicht gesehen.
space-about-default = So stellt der Mod es selbst ein, wenn er frisch installiert ist.
space-about-gen-off = Voxygen baut nichts. In der Ferne ist nur das, was du selbst gesehen hast.
space-about-gen-off-vss = Voxygen baut nichts. In der Ferne ist das, was du selbst gesehen hast, und das, was { $name } geschickt hat.
space-about-store-off = Der Mod hört auf, einen Vorrat zu halten, und bereitet das ferne Gelände jedes Mal neu vor. Der schon gebaute Vorrat bleibt auf der Festplatte, bis du ihn löschst.
space-about-unlimited = Der Vorrat wächst ohne Grenze: Der Mod schreibt, dass er so groß werden kann wie die Welt selbst.
space-about-cap = Der Mod hält höchstens { $size } fernes Gelände bereit und bereitet den Rest neu vor, wenn es gebraucht wird. Das ist zusätzliche Arbeit für den Computer.
space-about-cap-slow = Das Überflüssige räumt der Mod nach und nach weg, nicht sofort. Um sofort Platz zu schaffen, lösche den Vorrat oben: Der Mod baut ihn neu auf, aber nicht größer als dieser Wert.
space-about-detail-off = Ohne detaillierten Ring: Gleich hinter dem Radius beginnt der grobe Horizont.
space-about-detail = Ein detaillierter Ring, { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } breit.
space-about-narrower = Er ist schmaler als jetzt: Er braucht weniger Platz.
space-about-wider = Er ist breiter als jetzt: Er braucht mehr Platz.
space-knob-land = Radius von { $name }
space-knob-store = Vorrat von { $name }
space-knob-gen = Radius von { $name }
space-knob-detail = Detaillierter Ring von { $name }
space-far-title = Wie fernes Gelände funktioniert
space-far-you = Du
space-far-view = Die normale Sichtweite des Spiels
    .line = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }. Das ist die echte Welt, das Spiel zeichnet sie selbst.
space-far-voxy = Fernes Bild von Voxy
    .line = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }. Das ist nur ein Bild: Die Welt selbst ändert sich dadurch nicht.
space-far-vss-make = { $name } erzeugt echtes Gelände
    .line = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }. Das sind neue Chunks der Welt: Davon wachsen ihre Dateien.
space-far-vss-send = { $name } schickt fernes Gelände
    .line = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }, nur das Gelände, das es in der Welt schon gibt.
space-far-gen = { $name } baut ein Bild für Voxy
    .line = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }. Dabei werden keine Chunks der Welt erzeugt.
    .ticket = Bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }, über die normalen Chunks, aber sie werden nicht in der Welt gespeichert.
space-far-scale = Die Kreise sind nicht maßstabsgetreu: Sonst wäre die normale Sichtweite nur ein Punkt.
space-why-title = Was das für Dateien sind und was passiert, wenn du sie löschst
space-why-land = Gelände der Welt – { $size }
    .what = Das ist die Welt selbst: alles, was du gesehen und gebaut hast.
    .vss = Hier schreibt { $name } auch das neue Gelände dazu, das es in der Ferne erzeugt, bis zu { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    } ringsum.
    .after = Modivi bietet nicht an, es zu löschen: Es gehört dir.
space-why-voxy = Fernes Bild von Voxy – { $size }
    .what = Ein Bild der Welt in der Ferne, damit du weit sehen kannst. Die Welt selbst ändert sich darin nicht.
    .after = Wenn du es löschst, bleibt die Welt, wie sie war. In deiner Nähe baut Voxy das Bild wieder auf, während du spielst.
    .vss = Damit { $name } das ferne Gelände noch einmal schickt, gibt es in seinen Einstellungen (bei den Grafikeinstellungen) den Knopf „Re-download Terrain“.
    .gen = { $name } baut seinen Teil von selbst neu: Modivi entfernt auch seine Liste des schon Gebauten.
space-why-store = Vorrat von { $name } – { $size }
    .what = Fertiges fernes Gelände, damit es schneller an Voxy geschickt wird. Die Welt selbst ändert sich dadurch nicht.
    .after = Wenn du ihn löschst, bleiben die Welt und das Bild von Voxy, wie sie waren. Der Mod baut den Vorrat neu auf, wenn er wieder Gelände schickt.
space-why-dh = Distant Horizons – { $size }
    .what = Ein Bild der Welt in der Ferne für Distant Horizons. Die Welt selbst ändert sich darin nicht.
    .after = Wenn du es löschst, bleibt die Welt, wie sie war, und Distant Horizons baut das Bild neu auf.
space-why-trim = Zuschneiden und diese Dateien
    .text = Das Zuschneiden entfernt nur Chunks der Welt, in denen kaum jemand war. Ferne Bilder und Vorräte von Mods sind eigene Dateien: Das Zuschneiden rührt sie nicht an, und in der Ferne bleibt alles sichtbar.
    .vss = Aber das Gelände, das { $name } erzeugt hat, besteht aus echten Chunks: Das Zuschneiden kann sie entfernen, und der Mod erzeugt sie wieder, solange das Erzeugen an ist und der Radius gleich bleibt. Verkleinere deshalb zuerst oben den Radius.

space-home = { $size } lassen sich freigeben: Caches von Mods und alte Dateien.

space-big = Die größten Mods und Ressourcenpakete
    .hint = Wenn du etwas davon nicht brauchst, öffne es und klick auf „{ pages-remove }“.

space-others = Andere Launcher
    .about = Ihre Spiele liegen in eigenen Ordnern. Um ein Spiel genauer anzusehen, öffne es hier.
space-others-shared = Gemeinsame Dateien: Spielversionen, Bibliotheken, Java
space-others-shown = jetzt offen
space-others-open = Öffnen
    .tip = Dieses Spiel in Modivi zeigen
space-official = Offizieller Launcher

space-world-total = Die Welt braucht { $size }
space-world-caches = davon Caches von Mods – { $size }
space-what-downloads = Abgebrochene Downloads
    .tip = Teile von Dateien, deren Download abgebrochen ist. Beim nächsten Versuch macht Modivi dort weiter.
    .after = Wird so ein Download wiederholt, beginnt er von vorn.
