# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } und { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Heute um { $time } nachgesehen.
        [1] Gestern um { $time } nachgesehen.
       *[other] Nachgesehen: { $when }.
    }
wait-count = { $n ->
        [one] { $n } von { $all } Mods ist bereit.
       *[other] { $n } von { $all } Mods sind bereit.
    }

wait-page = Auf die Mods warten
    .about = Du hakst die Mods an, ohne die du nicht wechselst, und unter „{ main-nav-home }“ siehst du, welche davon schon für { $version } da sind.
    .go = Auf { $version } warten …
wait-page-next = Auf die nächste Version warten
    .about = Wenn eine neue Minecraft-Version erscheint, siehst du unter „{ main-nav-home }“, welche Mods dafür bereit sind.
    .go = Auf die nächste warten
wait-page-waiting = Wir warten auf { $n } { $n ->
        [one] Mod
       *[other] Mods
    }
wait-page-names = { $names }.
wait-who = Mods auswählen …
wait-stop = Nicht mehr warten

wait-choose = Auf Minecraft { $version } warten
    .about = Hake die Mods an, ohne die du nicht wechselst. Sind alle angehakten für { $version } da, erscheint unter „{ main-nav-home }“ der Knopf zum Wechseln.
    .ok = Warten
wait-choose-ready = { $n ->
        [one] { $n } von { $all } Mods ist schon bereit
       *[other] { $n } von { $all } Mods sind schon bereit
    }
wait-choose-list = Noch nicht bereit
wait-choose-risk = Ohne ihn verschwinden Sachen in { $place }
wait-choose-held = Selbst schon da, braucht aber { $kind ->
        [library] die Bibliothek
       *[mod] den Mod
    } { $needs }, und { $kind ->
        [library] die
       *[mod] der
    } fehlt noch
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Selbst schon da, läuft aber noch nicht zusammen mit { $needs }
wait-choose-stale = Seit über einem Jahr nicht aktualisiert, kommt vielleicht nie
wait-choose-updated = { $ago } aktualisiert
wait-choose-not-yet = Noch keine Version dafür
wait-choose-libraries = Bibliotheken brauchst du nicht anzuhaken: Ein Mod gilt als bereit, wenn auch seine Bibliotheken da sind.
wait-choose-unknown = { $n ->
        [1] { $names } ist nicht von Modrinth, darüber erfahre ich nichts. Sieh beim Autor nach.
       *[other] { $names } sind nicht von Modrinth, über sie erfahre ich nichts. Sieh bei den Autoren nach.
    }
wait-choose-net = Solange du wartest, fragt Modivi einmal am Tag bei Modrinth und { $loader } nach, was erschienen ist.

wait-home = Warten auf Minecraft { $version }
wait-home-next = Warten auf die nächste Minecraft-Version
    .text = Die neueste ist gerade { $version }, und die hast du schon. Erscheint die nächste, zeige ich, welche Mods dafür bereit sind.
wait-home-ready = Alle Mods, auf die du wartest, sind für Minecraft { $version } da
wait-home-off = { $n ->
        [1] { $names } ist noch nicht da und wird beim Wechsel ausgeschaltet.
       *[other] { $names } sind noch nicht da und werden beim Wechsel ausgeschaltet.
    }
wait-home-asking = Ich sehe nach, was schon da ist …
wait-home-silent = Ich konnte noch nicht nachsehen, was da ist. Später versuche ich es noch einmal.
wait-home-loader = { $loader } gibt es dafür noch nicht, und ohne ihn laufen keine Mods.
wait-home-newer = { $version } ist schon da, und Mods erscheinen vielleicht gleich dafür.
wait-home-held = Es fehlt nur noch { $name }: Der Mod selbst ist da, aber { $kind ->
        [library] seine Bibliothek
       *[mod] der dafür nötige Mod
    } { $needs } noch nicht.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Es fehlt nur noch { $name }: Der Mod selbst ist da, läuft aber noch nicht zusammen mit { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Die neuen Versionen sind da, nur die Dateien selbst sind noch zu prüfen.
wait-home-part = { $n ->
        [1] { $came } ist schon da.
       *[other] { $came } sind schon da.
    } Es fehlen noch: { $rest }.
wait-home-names = Es fehlen noch: { $names }.
wait-home-old = { $site ->
        [none] So war es { $ago }: Seitdem gibt es keine Verbindung.
       *[other] So war es { $ago }: Seitdem antwortet { $site } nicht.
    }
wait-newer = Auf { $version } warten
wait-how = So wechselst du
wait-absent = Wir warten noch auf { $n } { $n ->
        [one] Mod
       *[other] Mods
    } für { $version }
    .about = { $names }. Sind sie da, installierst du sie von hier aus.
wait-put = Für { $version } da: { $names }
    .ok = Installieren
wait-missing = Diese Mods gab es für { $version } noch nicht, als das Spiel installiert wurde. Sind sie da, erscheint unter „{ main-nav-home }“ der Knopf „{ wait-put.ok }“.
wait-missing-out = { $name }: schon da
