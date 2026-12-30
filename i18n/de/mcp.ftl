mcp-title = KI-Apps
mcp-about = Claude, ChatGPT oder eine andere KI auf diesem Computer kann dann über Modivi mit deinen Mods arbeiten. Eine eigene KI hat Modivi nicht.
mcp-tools = Der KI erlauben, Modivi zu fragen
    .hint = Sie sieht deine Mods, Probleme, Abstürze, Einstellungen und die Namen deiner Welten.
mcp-deeds = Sie darf das Spiel ändern
    .hint = Mods installieren, aktualisieren und ausschalten, Einstellungen ändern. Vorher zeigt sie dir einen Plan.
mcp-alone = Sofort machen, ohne den Knopf „{ mcp-plan-yes }“
    .hint = Die KI entscheidet selbst. Rückgängig machen kannst du es unter „{ history-title }“.
mcp-private = Die Antworten von Modivi gehen an die KI, die du verbindest.
    .hint = Deinen Benutzernamen, deinen Spielernamen, Ordner, Serveradressen und den Chat lässt Modivi in den Antworten weg.
mcp-past = Die Häkchen gelten für das, was die KI über Modivi macht.
    .hint = Hat sie selbst Zugriff auf die Dateien des Computers, kann sie das Spiel auch ohne Modivi ändern. Solche Änderungen kann Modivi nicht rückgängig machen.
mcp-connect-open = Verbinden …
mcp-history = Was die KI geändert hat
mcp-moved = Modivi liegt jetzt woanders, und die KI findet es nicht mehr. Verbinde sie neu.
mcp-connect = Eine KI verbinden
mcp-connect-needs = Du brauchst eine App auf diesem Computer: Im Browser oder auf dem Handy geht es nicht.
mcp-connect-place = Die KI startet Modivi von dort, wo es jetzt liegt, und dieser Ordner wird vielleicht einmal aufgeräumt. Verschiebe Modivi zuerst an einen festen Ort.
mcp-connect-drag = Modivi läuft gerade von einem vorübergehenden Ort, dort findet die KI es später nicht mehr. Zieh Modivi in den Ordner „Programme“ und öffne es von dort.
mcp-claude = Claude
mcp-claude-about = Claude öffnet die Seite von Modivi: Klicke dort auf „Installieren“. Die rote Warnung zeigt es bei jeder Erweiterung, die aus einer Datei kommt.
mcp-claude-connect = Mit Claude verbinden
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT öffnet die Seite von Modivi: Klicke dort auf „Verbinden“. Codex wird gleich mit verbunden.
mcp-chatgpt-again = Ist Modivi dort schon vorhanden, entferne es zuerst und verbinde es dann neu: Sonst startet ChatGPT Modivi weiter vom alten Ort.
mcp-chatgpt-connect = Mit ChatGPT verbinden
mcp-connect-shown = Die Seite von Modivi ist in { $app } geöffnet.
mcp-connect-none = Die App { $app } wurde auf diesem Computer nicht gefunden.
mcp-connect-failed = Die Seite von Modivi ließ sich in { $app } nicht öffnen.
mcp-other = Eine andere App
mcp-other-about = Jede App, die Programme über MCP verbinden kann: LM Studio, Claude Code.
mcp-other-copy = Einstellung kopieren
mcp-other-copied = Kopiert. Füge sie in die Einstellungen der App ein.
mcp-connect-then = Schreib der KI dann in ganz normalen Worten, zum Beispiel: „Schau über Modivi nach, warum mein Spiel abstürzt, und reparier es“.
mcp-connect-age = Jede KI hat ihre eigenen Altersregeln
mcp-page = Dein Minecraft: Java Edition: Mods, Abstürze und Einstellungen. Ändert nur dann etwas, wenn du es in Modivi erlaubst.
mcp-page-short = Mods, Abstürze und Einstellungen von Minecraft: Java Edition
mcp-alone-ask = Die KI selbst entscheiden lassen?
mcp-alone-does = Sie installiert, aktualisiert und schaltet Mods aus und ändert Einstellungen sofort, ohne zu fragen. Mods kommen nur von Modrinth, die alten Dateien bleiben in den Kopien.
mcp-alone-risk = Eine KI kann sich irren oder einer fremden Mod-Beschreibung glauben. Für immer löschen und Welten ändern kann sie nicht, und ein neuer, wenig bekannter Mod wartet trotzdem auf deinen Klick.
mcp-alone-yes = Erlauben
mcp-plan = { $n ->
        [one] Die KI schlägt { $n } Änderung vor
       *[other] Die KI schlägt { $n } Änderungen vor
    }
mcp-plan-reads = Die KI schlägt Änderungen vor
mcp-plan-reading = Ich prüfe, was dabei herauskommt …
mcp-plan-back = Die KI möchte ihre Änderung rückgängig machen
mcp-plan-from = { $app } · { $ago } · Spiel { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = KI
mcp-plan-words = Ihre Worte, von Modivi nicht geprüft:
mcp-plan-changed = Die Spieldateien haben sich inzwischen geändert, deshalb wurde der Plan neu berechnet. Schau ihn dir noch einmal an.
mcp-plan-yes = Anwenden
mcp-plan-no = Ablehnen
mcp-do = { $act ->
        [update] { $name } aktualisieren
        [older] Zur früheren Version von { $name } zurück
        [add] { $name } installieren
        [on] { $name } einschalten
        [off] { $name } ausschalten
        [remove] { $name } entfernen
       *[copy] Welt „{ $name }“ kopieren
    }
mcp-do-settings = Einstellung des Mods „{ $name }“
mcp-do-options = Einstellung des Spiels
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · von Modrinth
mcp-how-worlds = In { $place } gibt es Blöcke oder Gegenstände daraus: { $lost ->
        [off] Ohne den Mod verschwinden sie
       *[older] Mit der älteren Version verschwindet ein Teil davon
    }. { $copy ->
        [made] { $n ->
            [1] Modivi kopiert diese Welt zuerst.
           *[other] Modivi kopiert diese Welten zuerst.
        }
       *[there] { $n ->
            [1] Von dieser Welt gibt es schon eine Kopie.
           *[other] Von diesen Welten gibt es schon Kopien.
        }
    }
mcp-wait-copy = Die Welt „{ $world }“ lässt sich nicht kopieren: { $why }
mcp-wait-room = Für die Kopien der Welten fehlen { $lack }.
mcp-wait-unread = Die Datei von „{ $name }“ { $version } ließ sich nicht lesen, deshalb ist unklar, ob sie zu den anderen Mods passt.
mcp-wait-new = „{ $name }“ ist ein neuer und wenig bekannter Mod: { $loads ->
        [one] { $loads } Download
       *[other] { $loads } Downloads
    }, seit { $days ->
        [one] { $days } Tag
       *[other] { $days } Tagen
    } auf Modrinth.
mcp-task = { $n ->
        [one] Plan der KI: { $n } Änderung
       *[other] Plan der KI: { $n } Änderungen
    }
mcp-task-back = Rückgängig machen, was die KI geändert hat
mcp-failed = Der Plan der KI hat nicht geklappt, es wurde nichts geändert
mcp-failed-back = Die Änderungen der KI ließen sich nicht rückgängig machen
mcp-did = { $n ->
        [one] Die KI hat { $n } Änderung gemacht
       *[other] Die KI hat { $n } Änderungen gemacht
    }
mcp-did-words = { $ago } · ihre Worte: „{ $why }“
mcp-did-copied = { $n ->
        [1] Welt kopiert: { $names }
       *[other] Welten kopiert: { $names }
    }
mcp-did-fine = Modivi hat das Spiel danach geprüft: keine Probleme.
mcp-did-seen = Verstanden
mcp-did-undo = Rückgängig machen
mcp-did-more = und { $n } weitere
