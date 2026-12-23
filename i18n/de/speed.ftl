# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Mods für mehr Tempo, eine Sichtweite, die dein Computer schafft, und Speicher für das Spiel.
speed-home = Ruckelt das Spiel? Ich sage dir, welche Mods es schneller machen und was du ändern kannst.
    .button = Spiel beschleunigen

## The screen
speed-title = Ruckelt das Spiel?
speed-about = Was dem Spiel hilft, schneller zu laufen: Mods für mehr Tempo, was es bremst, wie weit es die Welt zeichnet und wie viel Speicher es hat.

speed-trouble = Was bremst
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine und { $with } funktionieren nicht zusammen: Das Spiel startet vielleicht nicht oder ruckelt noch mehr. Behalte lieber { $with }.
    .button = OptiFine ausschalten
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } und { $second } machen dasselbe und stören sich gegenseitig. Einer reicht.
    .button = { $second } ausschalten
# $name: the shader pack.
speed-shaders = Die Shader „{ $name }“ sind an. Sie sehen schön aus, sind für die Grafikkarte aber das Schwerste. Ruckelt das Spiel, probier es ohne sie.
    .button = Shader ausschalten

speed-mods = Mods für mehr Tempo
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Nur bekannte Mods.
       *[other] Nur bekannte Mods, die Millionen Spieler nutzen.
    } Auf Modrinth geprüft: Es gibt sie für { $game }.
speed-asking = Schaue auf Modrinth, was es für { $game } gibt …
speed-no-loader = Mods kommen zusammen mit einem Mod-Loader ins Spiel: Fabric, NeoForge oder einem anderen. Diese Spielversion hat keinen.
speed-offline = Das hat nicht geklappt: Modrinth war nicht erreichbar. Prüf die Internetverbindung.
    .button = Noch einmal versuchen
speed-all-set = Alles Wichtige für mehr Tempo ist schon da.
# $names: the mods for speed that are here.
speed-already = Schon da: { $names }
speed-install = Installieren
    .tip = Ich lade ihn von Modrinth mit allem, was er braucht. Unter „{ history-title }“ lässt er sich wieder entfernen.
speed-turn-on = Einschalten
    .tip = Er ist schon da, nur ausgeschaltet. Ich schalte ihn ein.
# $n: how many mods.
speed-install-all = Alle installieren: { $n }
    .tip = Ich lade sie von Modrinth mit allem, was sie brauchen. Ein Knopf unter „{ history-title }“ macht alles wieder wie vorher.

# What each mod does.
speed-mod-sodium = Zeichnet die Welt viel schneller. Bringt meist die meisten Bilder pro Sekunde.
speed-mod-embeddium = Zeichnet die Welt viel schneller. Das ist Sodium für Forge und NeoForge.
speed-mod-lithium = Beschleunigt die Welt selbst: Kreaturen, Mechanismen, Physik. Im Spiel ändert sich nichts.
speed-mod-canary = Beschleunigt die Welt selbst: Kreaturen, Mechanismen, Physik. Das ist Lithium für Forge.
speed-mod-ferritecore = Das Spiel braucht weniger Arbeitsspeicher.
speed-mod-modernfix = Das Spiel startet schneller und braucht weniger Arbeitsspeicher.
speed-mod-immediatelyfast = Zeichnet Texte, Symbole und Gegenstände auf dem Bildschirm und in Menüs schneller.
speed-mod-entityculling = Zeichnet keine Kreaturen und Truhen, die hinter Wänden versteckt sind.
speed-mod-moreculling = Zeichnet keine Blockseiten, die man ohnehin nicht sieht, etwa im Inneren von Laub.
speed-mod-dynamicfps = Ist das Spiel minimiert oder bist du in einem anderen Fenster, belastet es den Computer kaum.
speed-mod-badoptimizations = Spart unnötige Arbeit mit dem Himmel, dem Licht und Karten in der Hand.
speed-mod-c2me = Erzeugt und lädt neue Teile der Welt schneller.
speed-mod-scalablelux = Berechnet das Licht schneller, so lädt die Welt schneller.
speed-mod-slipstream = Bringt fertige Bilder schneller auf den Bildschirm des Mac.
speed-mod-gla = Gibt dem Spiel OpenGL 4.6 statt des älteren 4.1 von Apple: Aufwendige Shader und Mods wie Voxy brauchen es. Ein Teil des Codes ist geschlossen: Der Entwickler veröffentlicht ihn nicht.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Sichtweite
# $render, $sim: chunks now.
speed-distance-now = Jetzt: Sichtweite { $render } { $render ->
        [one] Chunk
       *[other] Chunks
    }, Simulationsweite { $sim } { $sim ->
        [one] Chunk
       *[other] Chunks
    }
speed-distance-about = Die Sichtweite ist, wie weit du die Welt siehst. Die Simulationsweite ist, wie weit um dich herum die Welt lebt: Pflanzen wachsen, Kreaturen laufen. Je weniger, desto leichter für den Computer.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = Der Computer hat { $gb } GB Arbeitsspeicher. Er schafft Sichtweite { $render } und Simulationsweite { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Die Sichtweite ist schon kleiner, und Modivi erhöht sie nicht.
       *[sim] Die Simulationsweite ist schon kleiner, und Modivi erhöht sie nicht.
    }
speed-distance-ok = Genau richtig für einen Computer mit { $gb } GB Arbeitsspeicher.
speed-distance-set = { $render } und { $sim } einstellen
    .tip = Der Nebel rückt näher, und das Spiel läuft schneller. Unter „{ history-title }“ lässt sich das rückgängig machen.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Wenn dem Spiel der Speicher ausgeht, stockt es oder stürzt ab: Dann gib ihm mehr. Reicht er aus, macht zusätzlicher Speicher es nicht schneller. { setup-memory-hint }
speed-no-file = Das Spiel hat noch keine eigenen Einstellungen. Starte es einmal, dann lässt sich hier die Weite ändern.
speed-next-start = Das Spiel übernimmt die Änderungen beim nächsten Start. Jede lässt sich unter „{ history-title }“ rückgängig machen.
