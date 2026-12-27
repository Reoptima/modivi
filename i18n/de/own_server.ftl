# Texts of src/own_server/: «Eigener Server», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client, its mods the Client-Modpack; a mod is
# clientseitig, serverseitig or needed on both (Modrinth's «Clientseitig», «Serverseitig», «Client und Server»).
# [words](term-…) marks words a tip explains: keep the mark round the same words of your language, with the
# same id. A line of a text may not start with "[".

# The page's name: «Ещё», Ctrl+K and the share button take it from here.
own_server-title = Eigener Server
own_server-about = Ein Server in einem Ordner auf diesem Computer: Modivi vergleicht seine Mods mit dem Client-Modpack und hilft, sie zu synchronisieren.
own_server-empty = Zeig Modivi den Ordner deines Servers
    .text = Dort liegen [server.properties](term-properties), der Ordner mods und die Startdatei. Modivi speichert die Ergebnisse im Ordner modivi und startet den Server nicht.
own_server-add-first = Server-Ordner auswählen
own_server-add = Server hinzufügen
    .tip = Noch einen Server-Ordner auswählen
own_server-forget = Aus der Liste entfernen
    .tip = Der Server verschwindet nur aus dieser Liste. Sein Ordner und seine Dateien bleiben, wie sie sind.
# The title of the system's window for picking a folder.
own_server-pick = Wo liegt dein Server?
own_server-reading = Ich lese den Server-Ordner …
own_server-checking = Ich prüfe die Mods des Servers …
# $folder: the folder's path.
own_server-gone = Im Ordner { $folder } gibt es keinen Server mehr: Er wurde verschoben oder gelöscht.

## What a picked folder is
own_server-is-game = Das ist ein Spiel-Ordner, kein Server-Ordner
    .text = In { $folder } liegen die Dateien des Clients. Für einen Server wähle den Ordner mit [server.properties](term-properties).
own_server-as-game = Als Spiel öffnen
own_server-not-server = Hier ist kein Server
    .text = In { $folder } liegen weder [server.properties](term-properties) noch die Dateien, die ein Server selbst anlegt. Wähle den Ordner, aus dem der Server gestartet wird.
own_server-both = Hier ist ein Spiel und ein Server
    .text = In { $folder } liegen die Dateien eines Clients und eines Servers. Diesen Ordner als Server öffnen?
    .ok = Als Server öffnen

## The server's card
own_server-on = Läuft
own_server-off = Gestoppt
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } ohne Mods
own_server-runs-unknown = { $engine } · die Spielversion ließ sich nicht herausfinden
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = Der Server hat keinen [Mod-Loader](term-loader): Die Mods bleiben im Ordner und wirken nicht.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Der Server antwortet unter [{ $address }](term-address): { $online } von { $max } Spielern
    .note = Solange der Server läuft, ändert Modivi seine Dateien nicht. Ansehen und vergleichen geht trotzdem.
own_server-held = Der Server läuft: Seine Dateien sind in Benutzung
own_server-silent = Unter [{ $address }](term-address) antwortet niemand: Der Server ist gestoppt
own_server-eula-none = Der Server wurde noch nie gestartet. Beim ersten Start legt er die Datei eula.txt an und hält sofort wieder an: So bittet er darum, die [EULA](term-eula) zu akzeptieren.
own_server-eula-false = Der Server startet nicht, solange in eula.txt nicht eula=true steht: So wird die [EULA](term-eula) akzeptiert. Lies die Vereinbarung und ändere es selbst, wenn du einverstanden bist: Modivi akzeptiert nicht für dich.
own_server-eula-read = EULA lesen
own_server-eula-open = eula.txt öffnen
    .tip = Die Datei öffnet sich in einem Textprogramm: Ändere dort false in true und speichere
own_server-again = { common-check-again }
    .tip = Den Server-Ordner noch einmal lesen und fragen, ob der Server läuft
own_server-world = Welt öffnen
    .tip = Die Karte der Welt dieses Servers, seine Spieler und ihre Fortschritte. Hier kannst du die Welt nur ansehen: Modivi ändert nichts an ihr.
own_server-folder = Ordner öffnen
own_server-history = { history-title }
    .tip = Was Modivi auf diesem Server geändert hat. Jede Änderung lässt sich rückgängig machen.
# $n: how many problems.
own_server-problems = Was dem Server im Weg steht ({ $n })

## The server against the player's game, the client
own_server-verdict-in = Das [Client-Modpack](term-client-pack) und der Server passen zusammen: Spieler können damit beitreten
# $n: how many mods.
own_server-verdict-maybe = Die Mods sind dieselben, aber { $n } { $n ->
        [one] Mod hat
       *[other] Mods haben
    } eine andere Version: Der Server lässt Spieler vielleicht nicht rein
own_server-verdict-out = Mit diesem [Client-Modpack](term-client-pack) kann man dem Server nicht beitreten
own_server-verdict-game = Der Server hat eine andere Spielversion oder einen anderen [Mod-Loader](term-loader)
own_server-count-not-on-server = Auf dem Server { $n ->
        [one] fehlt { $n } Mod
       *[other] fehlen { $n } Mods
    } aus dem Client-Modpack
own_server-count-not-mine = Im Client-Modpack { $n ->
        [one] fehlt { $n } Mod
       *[other] fehlen { $n } Mods
    } vom Server
own_server-count-other = { $n } { $n ->
        [one] Mod hat
       *[other] Mods haben
    } eine andere Version
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = Das Client-Modpack besteht aus den Mods deines Spiels { $game }
own_server-asking-modrinth = Ich frage noch Modrinth, welche Mods [clientseitig](term-client-mod) und welche [serverseitig](term-server-mod) sind …
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = Der Server hat { $server }, und der Client hat { $mine }. Zuerst brauchen beide dieselbe Spielversion und denselben [Mod-Loader](term-loader): Mods für eine andere Version laufen dort nicht.
# $engine: the server's loader.
own_server-loader-where = Modivi ändert den Loader des Servers nicht. Er wird mit dem Server-Installer von der Website von { $engine } eingebaut.
own_server-loader-none = Der Server hat keinen [Mod-Loader](term-loader). Er wird mit einem Server-Installer eingebaut, zum Beispiel von der Website von Fabric. Modivi fasst ihn nicht an.
own_server-to-server = Mit dem Client synchronisieren
    .tip = Die Mods des Client-Modpacks, die der Server braucht, auf den Server legen, andere Versionen durch die eigenen ersetzen und die clientseitigen Mods entfernen. Vorher zeige ich dir eine Liste mit Häkchen.
    .ok = Synchronisieren
    .note = Ich ändere im Ordner des Servers „{ $name }“. Alles Ersetzte und Entfernte kommt in eine Kopie: Du kannst es unter „{ history-title }“ dieses Servers zurückholen.
own_server-to-game = Vom Server übernehmen
    .tip = Die Mods vom Server, die im Client fehlen, und ihre neueren Versionen in den Client legen. Vorher zeige ich dir eine Liste mit Häkchen.
    .ok = Übernehmen
    .note = Ich übernehme die Mods aus dem Ordner des Servers „{ $name }“ und lege sie in dein Spiel. Zurückholen kannst du es unter „{ history-title }“.
own_server-share = Client-Modpack teilen
    .tip = Gib Spielern das Client-Modpack als Datei, als Bild oder über WLAN. Wenn es zum Server passt, können sie damit beitreten.
own_server-nothing = Nichts zu ändern: Es passt schon alles zusammen
# A batch for a server that is running. $name: the server's folder.
own_server-running = Der Server „{ $name }“ läuft
    .ok = { own_server-again }
    .note = Solange der Server läuft, werden Mods nicht geändert: Er hält sie fest, und neue würden erst nach einem Neustart wirken. Halte den Server an und drücke dann „{ own_server-again }“.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Client und Server ({ $n })
    .text = Diese Mods werden im [Client](term-client) und auf dem Server gebraucht, und zwar in denselben Versionen: Sonst lässt der Server den Spieler nicht rein.
own_server-group-server = Serverseitige Mods ({ $n })
    .text = [Serverseitige Mods](term-server-mod) laufen nur auf dem Server: Im Client fehlen sie, das ist richtig so.
own_server-group-game = Clientseitige Mods ({ $n })
    .text = [Clientseitige Mods](term-client-mod) laufen nur im Spiel: Der Server braucht sie nicht.
own_server-group-unknown = Seite nicht angegeben ({ $n })
    .text = Modrinth kennt diese Mods nicht, und die Mods selbst geben ihre [Seite](term-side) nicht an. Entscheide selbst.
own_server-group-notes = Nur zur Info ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: im Client { $mine }, auf dem Server { $theirs }
own_server-row-not-on-server = { $name } – nicht auf dem Server
own_server-row-not-mine = { $name } – nicht im Client
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Gleich ({ $n }): { $names }
own_server-row-extra = { $name } – [clientseitig](term-client-mod) und trotzdem auf dem Server: Kann den Start verhindern
own_server-row-skipped = { $name } – [clientseitig](term-client-mod) und trotzdem auf dem Server: Der Server lädt ihn nicht, er kann weg
own_server-row-unsure-mine = { $name } – im Client, nicht auf dem Server
own_server-row-unsure-theirs = { $name } – auf dem Server, nicht im Client

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Auf den Server legen
own_server-group-swap = Auf dem Server ist eine andere Version – aus dem Client einsetzen
own_server-group-extra = Clientseitige Mods – vom Server entfernen
own_server-group-out = Nur auf dem Server, aber der Client braucht sie auch – vom Server entfernen
own_server-group-unsure = Seite nicht angegeben – auf den Server legen
own_server-group-take = In den Client legen
own_server-group-newer = Auf dem Server neuer
own_server-group-unsure-game = Seite nicht angegeben – in den Client legen
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: von { $from } auf { $to }{ $newer ->
        [theirs] {" "}(auf dem Server neuer)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: von { $from } auf { $to }
own_server-line-out = { $name }
# Under the window's list of what stays as it is.
own_server-kept = { $name } – serverseitig, bleibt

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Plugins ({ $n })
own_server-plugins-none = Der Ordner plugins ist noch leer.
own_server-plugins-update-all = Alle aktualisieren ({ $n })
    .tip = Neue Versionen von Modrinth für diesen Server. Ich zeige dir zuerst, was darin neu ist.
# The tip of a plugin's switch.
own_server-plugin-is-on = Das Plugin ist an. Ein ausgeschaltetes bleibt im Ordner, der Server lädt es nur nicht.
own_server-plugin-is-off = Das Plugin ist aus. Schalte es ein, dann lädt der Server es beim nächsten Start.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = nur für Paper
own_server-plugin-not-on-modrinth = nicht auf Modrinth
own_server-plugin-settings = Einstellungen
# $version: the new version.
own_server-plugin-update = Auf { $version } aktualisieren
own_server-settings = Servereinstellungen
    .tip = Servereigenschaften (server.properties) und andere Einstellungsdateien des Servers – im selben Fenster wie die Mod-Einstellungen
    .mods = Servereigenschaften (server.properties) und die Einstellungen seiner Mods aus dem Ordner config – im selben Fenster wie die Einstellungen der Mods deines Spiels
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = das ist kein Plugin
own_server-plugin-is-mod = das ist ein Mod, kein Plugin: Paper und Spigot führen keine Mods aus
own_server-plugin-broken = seine plugin.yml lässt sich nicht lesen
# $file: the file; $why: one of the three above.
own_server-plugin-bad = Im Ordner plugins liegt „{ $file }“: { $why }. Die Datei gehört dort wahrscheinlich nicht hin.
own_server-plugin-twice = Das Plugin „{ $name }“ liegt zweimal vor. Der Server lädt nur eines – das alte entfernst du am besten.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = Das Plugin „{ $name }“ braucht das Plugin „{ $dep }“, und das fehlt. Ohne es startet „{ $name }“ nicht.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = „{ $name }“ ist für Minecraft { $api } und neuer gemacht, der Server ist aber { $mc }. Der Server lädt es nicht.
own_server-plugin-paper-only = „{ $name }“ läuft nur auf Paper, und dieser Server ist Spigot.
