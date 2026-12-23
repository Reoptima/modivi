# Texte von src/launcher/quiz.rs und quiz_view.rs. Die Hinweise stehen in der russischen Datei.

quiz-title = Mods aussuchen
quiz-about = Ein paar Fragen, und Modivi sucht Mods aus, die zu deiner Spielweise passen. Es installiert nur, was noch fehlt.
quiz-step = Schritt { $n } von 2: { $name }
quiz-step-loader = Loader
quiz-step-wishes = Was du im Spiel willst
quiz-next = Weiter

quiz-loader-question = Welcher Mod-Loader soll installiert werden?
quiz-loader-about = Der Loader startet die Mods. Jeder Mod ist für seinen Loader gemacht, deshalb entscheidet die Wahl, welche Mods du installieren kannst.
quiz-mod-first = „{ $name }“ braucht einen Mod-Loader, und dieses Spiel hat noch keinen. Installiere den Loader hier und hole dir den Mod danach unter „{ main-nav-catalog }“.
quiz-recommended = Empfohlen
quiz-count = Mods für Minecraft { $mc } auf Modrinth: { $count }.
quiz-count-most = Die meisten Mods für Minecraft { $mc } auf Modrinth: { $count }.
quiz-site = Webseite { $site }
quiz-fabric-first = Erscheint für neue Spielversionen meist als Erster: am Tag ihres Erscheinens oder früher.
quiz-fabric-modivi = Modivi installiert ihn selbst, zusammen mit Fabric API, und entfernt ihn genauso – als ein Eintrag unter „{ history-title }“.
quiz-fabric-guide = Wie man ihn installiert und wo man Mods findet
quiz-neoforge-old = Die meisten Mods für NeoForge gibt es für Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Für ihn und für Forge sind viele große Mods über Technik und Magie gemacht – Create, Mekanism, Applied Energistics 2. Für neue Spielversionen erscheinen sie meist später.
quiz-neoforge-how = Wird mit dem eigenen Installer von der NeoForge-Webseite installiert. Sobald er drin ist, bemerkt Modivi ihn und kommt zu diesen Fragen zurück.
quiz-quilt = Eine Abspaltung von Fabric: Er startet die meisten Mods für Fabric, und die Mods nehmen Fabric API von ihm. Der Loader ist seit 2022 in der Beta; seine eigene Bibliothek QSL hat Quilt im Dezember 2025 eingestellt. Modivi installiert ihn selbst.
quiz-forge = Der Loader, von dem sich 2023 NeoForge abgespalten hat. Wird vor allem für ältere Modpacks gebraucht. Wird mit dem eigenen Installer von seiner Webseite installiert.
quiz-forge-old = Die meisten Mods für Forge gibt es für Minecraft 1.20.1: { $count }.
quiz-more-loaders = Zwei weitere Loader: Quilt und Forge
quiz-no-numbers = Wie viele Mods jeder hat, lässt sich gerade nicht herausfinden: Modrinth hat nicht geantwortet.
quiz-loader-bar = Loader: { $loader }

quiz-with = Spielst du mit anderen?
    .hint = Wenn nur im Einzelspieler, kreuze nichts an.
quiz-host = Meine Welt für Freunde
    .text = Im Spiel ist das der Knopf „Im LAN öffnen“: Freunde kommen über WLAN in der Nähe oder über das Internet dazu.
quiz-server = Auf einem Server
    .text = Ein Server aus „Mehrspieler“. Manche Mods funktionieren dort nur, wenn der Server sie auch hat.
quiz-what = Was soll dazukommen?
    .hint = Du kannst mehrere wählen.
quiz-faster = Schneller
    .text = Mehr Bilder pro Sekunde, ein flüssigeres Spiel.
quiz-prettier = Schöner
    .text = Shader: Licht, Schatten, Wasser und Himmel.
quiz-handier = Bequemer
    .text = Karte, Rezepte, Hinweise, Inventar.
quiz-new = Neues im Spiel
    .text = Mobs, Blöcke, Abenteuer. Deine Welten werden von diesen Mods abhängen.

quiz-list = Was ich installiere
quiz-group = { $wish }: { $n } von { $all } – { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } von { $all }
quiz-group-none = { $wish }: nichts zu installieren
quiz-looking = Ich schaue, was für Minecraft { $mc } erschienen ist …
quiz-looking-new = Ich schaue, welche Spielversion passt und was dafür erschienen ist …
quiz-other-game = Für Minecraft { $shown } gibt es kein { $loader } mit Fabric API, deshalb installiere ich es für Minecraft { $mc }.
quiz-failed = Modrinth ließ sich nicht fragen: { $error }
quiz-is-off = Schon da, aber ausgeschaltet – ich schalte ihn ein
quiz-taken = Schon da: { $name }
quiz-refused = Verträgt sich nicht mit „{ $name }“
quiz-not-out = Für { $mc } noch nicht erschienen
quiz-unasked = Bei Modrinth ließ sich das nicht herausfinden
quiz-needs-shaders = Braucht Iris: ohne ihn ist der Shader nicht zu sehen
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Was „{ $name }“ ist: Beschreibung und Bilder
quiz-none-out = Die Mods dieses Sets sind für { $loader } { $mc } noch nicht erschienen.
quiz-speed-page = Was du sonst noch tun kannst: „{ speed-title }“
quiz-already = Schon da: { $names }
quiz-who-host = nur bei dir
    .tip = Freunde müssen ihn nicht installieren: Sie kommen auch ohne diesen Mod dazu.
quiz-who-all = bei allen nötig
    .tip = Funktioniert nur, wenn alle, die zusammen spielen, ihn haben, und auch der Server.
quiz-server-about = Mods für Geschwindigkeit, Karte und Rezepte lässt jeder Server zu. Mods mit neuen Blöcken müssen dieselben sein wie auf dem Server – das zeigt die Serverprüfung.
quiz-new-about = Solche Mods gibt es zu Tausenden, und aussuchen solltest du sie lieber selbst. Unter „{ main-nav-catalog }“ gibt es die Bereiche „{ ui-category-adventure }“, „{ ui-category-mobs }“, „{ ui-category-worldgen }“ und „{ ui-category-decoration }“.
quiz-new-find = „{ main-nav-catalog }“ öffnen
quiz-api = Und Fabric API – die Grundlage, die fast jeder Fabric-Mod braucht.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Grundlage
quiz-api-row = Fast jede Fabric-Mod braucht sie: Viele starten ohne sie nicht.
quiz-nothing-asked = Kreuze an, was du im Spiel willst.

quiz-mod-iris = Zeigt Shader und arbeitet mit Sodium zusammen.
quiz-mod-oculus = Zeigt Shader in einem Spiel mit Forge.
quiz-mod-complementary = Ein Shader: weiches Licht, Schatten, Wasser und Wolken. Wird sofort eingeschaltet; ausschalten kannst du ihn in der Liste „{ pages-tab-shaders }“.
quiz-mod-lights = Eine Fackel in der Hand leuchtet die Umgebung aus, nicht nur eine aufgestellte.
quiz-mod-minimap = Eine kleine Karte in der Ecke des Bildschirms.
quiz-mod-worldmap = Eine große Karte von allem, was du schon erkundet hast.
quiz-mod-jei = Rezepte für alle Gegenstände: was woraus hergestellt wird.
quiz-mod-jade = Ein Hinweis oben am Bildschirm: welcher Block oder welches Wesen vor dir ist.
quiz-mod-appleskin = Zeigt, wie sättigend Essen ist.
quiz-mod-mousetweaks = Gegenstände im Inventar schneller verschieben, mit der Maus und dem Mausrad.
quiz-mod-zoomify = Heranzoomen wie mit einem Fernrohr, auf einer Taste.
quiz-mod-e4mc = Gibt deiner Welt eine Adresse, über die Freunde aus dem Internet dazukommen, ohne den Router einzurichten. Die Verbindung läuft über die Server des Mod-Autors.
quiz-mod-voice = Sprechen mit denen, die in deiner Welt spielen. Funktioniert in einer Welt, die im LAN über WLAN in der Nähe geöffnet ist; über e4mc geht die Stimme nicht. Nicht von selbst angekreuzt: Kreuze ihn an, wenn du mit der Stimme reden willst.
quiz-server-jei = Auf einem Server sieht man Rezepte nur, wenn JEI auch dort installiert ist.
quiz-server-minimap = Manche Server erlauben nicht, andere Spieler und Mobs auf der Karte zu zeigen.

quiz-bar-first = Installiere zuerst { $loader }
quiz-by-hand = Lade den Installer von der Webseite von { $loader } herunter, öffne ihn, wähle { common-install-client } und bestätige. Der Installer ist eine .jar-Datei; öffnet sie sich nicht, fehlt auf dem Computer Java – dann nimm lieber Fabric. Sobald der Loader drin ist, bemerkt Modivi ihn und öffnet diese Liste.
quiz-pick-fabric = Fabric wählen

quiz-bar = { $n ->
        [one] { $n } Mod
       *[other] { $n } Mods
    } für { $loader } und Minecraft { $mc }
quiz-install = { $n ->
        [one] { $n } Mod installieren
       *[other] { $n } Mods installieren
    }
    .tip = Alles kommt als ein Eintrag unter „{ history-title }“ hinein – und lässt sich genauso zurücknehmen.
quiz-bar-none = Alles Angekreuzte ist schon da
quiz-see-list = Liste ansehen

quiz-after = Nach der Installation
    .catalog = Weitere Mods finden
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Die Mods dieser Sets fügen keine neuen Blöcke oder Gegenstände hinzu, deine Welten hängen also nicht von ihnen ab: Jeden kannst du später abschalten. Und wenn dir etwas nicht gefällt, kommt alles unter „{ history-title }“ zurück.
quiz-ask-check = Wenn diese Mods installiert werden, startet das Spiel vielleicht nicht

quiz-other-no-loader = Diese Instanz hat keinen Mod-Loader. Den installiert { $launcher }: in den Einstellungen dieser Instanz oder in einer neuen Instanz mit Fabric. Sobald der Loader dort ist, komm hierher zurück – Modivi sucht dann Mods aus.
quiz-has-loader = Loader: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = Den Loader ändert { $launcher }, in den Einstellungen der Instanz.

quiz-offer = Noch Mods aussuchen?
    .text = Ein paar Fragen, und Modivi schlägt Mods für Geschwindigkeit, Aussehen, Bequemlichkeit und das Spielen mit Freunden vor. Es installiert nur, was noch fehlt.
    .later = Nicht jetzt
    .never = Nicht mehr fragen

quiz-ask-new = Mit Mods spielen?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = { $n ->
        [one] { $n } Mod installieren?
       *[other] { $n } Mods installieren?
    }
quiz-ok = Installieren
quiz-ask-what = Modivi installiert { $loader } { $version } für Minecraft { $mc } und fügt dem Launcher die Installation „{ $name }“ hinzu. Der Launcher wählt sie von selbst aus.
quiz-ask-download = Das Spiel { $mc } selbst lädt der Launcher herunter, wenn du dort auf „{ starter-play }“ klickst. Der erste Start dauert deshalb länger als sonst.
quiz-ask-close = Schließe vorher den Minecraft-Launcher: Ein offener Launcher sieht die neue Installation nicht.
quiz-ask-open = Der Minecraft-Launcher ist gerade offen. Schließe ihn und klicke dann auf „{ quiz-ok }“.
quiz-mod-menu = Ein „Mods“-Knopf im Spielmenü mit allen Mods und ihren Einstellungen.
