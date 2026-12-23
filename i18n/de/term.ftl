# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = Client – das Minecraft-Spiel auf dem Computer eines Spielers, mit dem er auf den Server geht. Hier ist das dein Spiel in Modivi.
term-client-pack = Client-Modpack – die Mods, die Spieler installieren, um auf den Server zu kommen: alles, was der Server braucht, und clientseitige Mods für mehr Komfort. Hier sind das die Mods deines Spiels.
term-client-mod = Clientseitige Mods laufen nur im Spiel des Spielers: Oberfläche, Minikarte, Shader, Beschleunigung. Der Server braucht sie nicht: Manche Mod-Loader überspringen sie dort, bei anderen können sie den Start des Servers verhindern.
term-server-mod = Serverseitige Mods laufen nur auf dem Server: Backups, Spielerrechte, Schutz von Bauwerken. Spieler müssen sie nicht installieren.
term-side = Die Seite sagt, wo Mods laufen: im Client, auf dem Server oder auf beiden. Angegeben wird sie vom Autor auf Modrinth oder in der Datei der Mod selbst.
term-loader = Mod-Loader – ein Programm, das Mods startet: Fabric, Quilt, Forge oder NeoForge. Mods für einen Loader laufen mit einem anderen nicht, darum müssen Server und Client denselben haben.
term-eula = EULA – die Lizenzvereinbarung von Minecraft (Mojang): Regeln für alle, die das Spiel und einen Server starten. Solange sie nicht akzeptiert ist, startet der Server nicht.
term-address = Die Adresse des Servers auf diesem Computer. 127.0.0.1 ist dieser Computer selbst, die Zahl nach dem Doppelpunkt ist der Port: Über ihn kommen Spieler auf den Server. Der übliche Minecraft-Port ist 25565.
term-properties = server.properties – die Servereigenschaften: die wichtigste Einstellungsdatei des Servers. Dort stehen Spielmodus, Schwierigkeit, wie viele Spieler rein dürfen und der Port. Der Server legt sie beim ersten Start an.
term-java = Java – das Programm, auf dem Minecraft auf dem Computer läuft. Neue Spielversionen brauchen eine neue Java; der Minecraft-Launcher installiert die passende selbst.
term-ram = Arbeitsspeicher (RAM) – der Speicher des Computers, in dem laufende Programme arbeiten. Wenn er knapp wird, werden Programme langsam oder schließen sich.
term-game-memory = Speicher des Spiels – wie viel vom Arbeitsspeicher des Computers das Spiel belegen darf. Er wird im Launcher eingestellt. Zu wenig: Das Spiel ruckelt und stürzt ab. Zu viel: Der ganze Computer wird langsam.
term-jvm-args = JVM-Argumente – eine Zeile mit Java-Einstellungen in der Installation des Minecraft-Launchers. Die Zahl hinter -Xmx darin bestimmt, wie viel Speicher das Spiel belegen darf: -Xmx6G sind 6 GB.
term-port = Port – die Nummer einer „Tür“ am Computer, über die das Spiel sich mit dem Server verbindet. Er steht in der Adresse hinter dem Doppelpunkt. Der übliche Minecraft-Port ist 25565.
term-chunk = Chunk – ein Stück der Welt aus 16 × 16 Blöcken. Das Spiel erzeugt, speichert und zeigt die Welt in Chunks; auch die Sichtweite wird in Chunks gezählt.
term-datapack = Datenpaket – eine Sammlung von Daten für eine Welt: Rezepte, Bauwerke, neue Regeln. Meist liegt es im Ordner der Welt und wirkt nur dort.
term-no-spawn = Ein Monster erscheint nicht, wo Licht von Fackeln und anderen Blöcken ist; auf Glas, Laub, Eis, einer unteren Stufe, einem Trampelpfad oder Ackerboden; wo weniger als zwei Blöcke Höhe sind; im Wasser und auf Schienen; näher als 24 Blöcke am Weltspawn; in den Biomen „Pilzland“ und „Tiefes Dunkel“. Außerdem erscheinen Monster nicht näher als 24 Blöcke an einem Spieler. Eine Spinne braucht einen Block Höhe, aber mehr Breite, ein Enderman drei Blöcke: ihre Orte markiert die Ebene nicht. Schleime und Ertrunkene haben eigene Regeln.
term-portal-search = Wo das Spiel ein Portal sucht: ein Quadrat um den nötigen Punkt auf der anderen Seite, im Nether 16 Blöcke in jede Richtung, in der Oberwelt 128, in jeder Höhe. Das Spiel nimmt das nächste Portal darin, und wenn dort keins ist, baut es ein neues neben dem Punkt.
term-portal-one-way = Ein Portal in eine Richtung führt zu einem Portal, dessen Weg zurück nicht zu ihm führt, sondern zu einem dritten. Das Spiel merkt sich keine Paare: Bei jedem Durchgang sucht es neu das nächste Portal auf der anderen Seite.
term-fresh = Eine ganz neue Version hat öfter Fehler: Erst wenige haben sie ausprobiert. Meist behebt der Autor sie schnell, darum wartest du besser ein, zwei Tage.
