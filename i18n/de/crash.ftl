crash-what-block = Block

crash-what-mob = Kreatur

crash-what-item = Gegenstand

crash-what-picture = Bild

crash-when = { $day }. { $month ->
        [1] Januar
        [2] Februar
        [3] März
        [4] April
        [5] Mai
        [6] Juni
        [7] Juli
        [8] August
        [9] September
        [10] Oktober
        [11] November
       *[12] Dezember
    }, { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } – { $to }

crash-pc-memory = Dem Computer ging der [Arbeitsspeicher](term-ram) aus, und [Java](term-java) musste anhalten. Schließe vor dem Spielen den Browser und andere schwere Programme.

crash-pc-memory-too-much = Dem Computer ging der [Arbeitsspeicher](term-ram) aus, und [Java](term-java) musste anhalten. Schließe vor dem Spielen den Browser und andere schwere Programme. Außerdem ist dem Spiel zu viel zugeteilt: { $now } GB von { $pc } GB des Computers. Besser sind { $give } GB.

crash-memory-give = Dem Spiel ging der [Speicher](term-game-memory) aus: Es durfte bis zu { $now } GB nehmen. Gib ihm { $give } GB – dein Computer hat { $pc } GB, das reicht auch für die anderen Programme.

crash-memory-max = Dem Spiel ging der [Speicher](term-game-memory) aus, aber mehr als { $now } GB kannst du ihm nicht geben: Dein Computer hat nur { $pc } GB. Eine kleinere Sichtweite in den Spieloptionen oder weniger Mods helfen.

crash-memory-launcher = Dem Spiel ging der [Speicher](term-game-memory) aus. Gib ihm mehr: Öffne im Minecraft-Launcher „Installationen“, wähle deine Version, klick auf „Mehr Optionen“ und erhöhe bei „[JVM-Argumente](term-jvm-args)“ die Zahl hinter -Xmx (-Xmx6G sind 6 GB).

crash-memory-launcher-had = Dem Spiel ging der [Speicher](term-game-memory) aus (es hatte bis zu { $mb } MB). Gib ihm mehr: Öffne im Minecraft-Launcher „Installationen“, wähle deine Version, klick auf „Mehr Optionen“ und erhöhe bei „[JVM-Argumente](term-jvm-args)“ die Zahl hinter -Xmx (-Xmx6G sind 6 GB).

crash-memory-other = Dem Spiel ging der [Speicher](term-game-memory) aus. Gib ihm mehr: Öffne im Programm { $launcher } die Einstellungen dieser Instanz und erhöhe dort den Speicher.

crash-memory-other-had = Dem Spiel ging der [Speicher](term-game-memory) aus (es hatte bis zu { $mb } MB). Gib ihm mehr: Öffne im Programm { $launcher } die Einstellungen dieser Instanz und erhöhe dort den Speicher.

crash-java-mod = „{ $name }“ ist für eine neuere Minecraft-Version gemacht: Er braucht [Java](term-java) { $need }, aber das Spiel läuft mit Java { $have }. Installiere seine Version für dein Spiel.

crash-java-some = Irgendein Mod ist für eine neuere Minecraft-Version gemacht: Er braucht [Java](term-java) { $need }, aber das Spiel läuft mit Java { $have }. Installiere Mods für deine Spielversion.

crash-java-newer = Irgendein Mod ist für eine neuere Minecraft-Version gemacht als deine. Installiere Mods für deine Spielversion.

crash-missing-in-game = { $who ->
        [named] „{ $name }“
       *[some] Irgendein Mod
    } sucht im Spiel selbst etwas, das es dort nicht gibt: Er ist für eine andere Minecraft-Version gemacht. Installiere seine Version für dein Spiel.

crash-missing-in-mod = { $who ->
        [named] „{ $name }“
       *[some] Irgendein Mod
    } sucht in „{ $owner }“ etwas, das es dort nicht gibt: Ihre Versionen passen nicht zueinander. Aktualisiere beide – oder geh zur früheren Version von „{ $owner }“ zurück, wenn du ihn kürzlich aktualisiert hast.

crash-missing-mod = { $who ->
        [named] „{ $name }“
       *[some] Irgendein Mod
    } sucht einen Teil eines anderen Mods ({ $part }), aber der fehlt. Wahrscheinlich braucht es noch einen Mod: Auf der Seite des Mods steht, was er verlangt.

crash-mixin = „{ $name }“ konnte seinen Code nicht in das Spiel einbauen. Das passiert, wenn der Mod für eine andere Minecraft-Version gemacht ist oder einen anderen Mod stört. Aktualisiere ihn – oder schalte ihn aus.

crash-loading = Der Mod „{ $name }“ wurde nicht geladen, und das Spiel wurde beendet. Das passiert, wenn er für eine andere Minecraft-Version gemacht ist oder einen Fehler hat. Aktualisiere ihn – oder schalte ihn aus.

crash-disk-full = Auf der Festplatte ist kein Platz mehr, und das Spiel konnte keine Datei schreiben. Schaffe Platz: Unter „{ space-title }“ siehst du, was am meisten braucht.

crash-gpu = Das Spiel lief auf der schwächeren Grafikkarte „{ $used }“, obwohl der Computer eine stärkere hat – „{ $better }“. { $os ->
    [windows] Schalte sie für Minecraft ein: Klick in den Windows-Grafikeinstellungen auf „{ $browse }“, { $java ->
            [found] wähle die Java des Spiels (den Pfad kannst du mit dem Knopf kopieren)
           *[unknown] wähle die javaw.exe, mit der das Spiel startet
        } und stelle „{ $high }“ ein.
    [macos] Damit das Spiel die stärkere nutzt, schalte in den Batterie-Einstellungen von macOS den automatischen Wechsel der Grafikkarte aus.
   *[other] Starte das Spiel auf der stärkeren: Viele Launcher haben dafür eine Einstellung, sonst hilft die Umgebungsvariable DRI_PRIME=1 (bei einer NVIDIA-Karte der Befehl prime-run).
}
crash-browse = Durchsuchen
crash-high-performance = Hohe Leistung

crash-driver = Der Treiber der Grafikkarte ist abgestürzt, nicht das Spiel selbst. Meistens hilft es, einen neuen Treiber von der Webseite des Grafikkartenherstellers zu installieren.

crash-driver-vendor = Der Treiber der Grafikkarte ist abgestürzt, nicht das Spiel selbst. Meistens hilft es, einen neuen Treiber von der Webseite von { $vendor } zu installieren.

crash-maximum = { $rule } oder älter
crash-fabric-missing = Für { $owner } fehlte damals { $target }.
crash-fabric-conflict = { $owner } ist mit { $target } nicht kompatibel. Damals war Version { $found } installiert.
crash-fabric-version = { $owner } benötigte { $target }. Damals war Version { $found } installiert.
crash-fabric-unknown = { $name } – keine aktive Version bestätigt
crash-fabric-now = Jetzt im Spiel · { $list }
crash-startup = Der Mod-Loader wollte das Spiel nicht starten: Es fehlen Mods oder sie passen nicht zueinander. Schau auf der Seite „Mein Spiel“ nach – dort gibt es wahrscheinlich schon einen Knopf, der das behebt.

crash-shaders-not-it = Die Shader sind nicht schuld: Das Spiel ist mit und ohne sie abgestürzt.

crash-shaders-on = Beim Absturz waren diese Shader eingeschaltet: { $names }.

crash-shaders-try = Beim Absturz waren diese Shader eingeschaltet: { $names }. Probier einen anderen Shader oder spiel ohne Shader – wenn der Absturz dann weg ist, lag es an ihnen.

crash-suspect-gone = „{ $name }“ wurde seitdem entfernt. Wenn der Absturz nicht wiederkommt, lag es an ihm.

crash-suspect-updated = „{ $name }“ wurde seitdem aktualisiert (vorher { $then }, jetzt { $now }) – vielleicht ist der Fehler schon behoben.

crash-suspect-off = Schalte „{ $name }“ aus und wiederhole die gleichen Schritte im Spiel. Schalte den Mod dann wieder ein und vergleiche das Ergebnis.

crash-suspect-several = Im Bericht sieht man nicht, welcher dieser Mods schuld ist. Prüfe sie einzeln und fang mit „{ $name }“ an: Schalte ihn aus, wiederhole die gleichen Schritte im Spiel und schalte ihn wieder ein. Wenn das Spiel ohne einen der Mods nicht abstürzt, liegt es höchstwahrscheinlich an ihm.

crash-no-suspect = Im Bericht sieht man nicht, welcher Mod schuld ist. Wenn der Absturz wiederkommt, öffne den Bericht und zeig ihn dem, der die Mods zusammengestellt hat, oder dem Entwickler des Mods.

crash-only-engine = Im Fehler tauchen nur Mods auf, durch die fast alles läuft – sie sind selten selbst schuld. Wenn der Absturz wiederkommt, zeig den Bericht dem Entwickler von einem davon.

crash-pack = Du kannst auch das Ressourcenpaket „{ $name }“ eine Weile ausschalten: Es ändert das, woran das Spiel kaputtgegangen ist.
