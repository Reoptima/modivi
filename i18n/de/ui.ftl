ui-tag-beta = {" "}(Beta)

ui-tag-alpha = {" "}(Alpha)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Strg
}
ui-key-shift = Umschalt

ui-short-list = { $names } und { $rest } weitere
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, Aktualisierungen: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Wird in { $n } { $n ->
        [one] Sekunde
       *[other] Sekunden
    } verfügbar
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Warte noch { $n } { $n ->
        [one] Sekunde
       *[other] Sekunden
    }: Der Knopf geht, sobald der Streifen darauf voll ist.
ui-waiting = Einen Moment
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n } %
ui-back-keys = Geht auch mit Alt + Pfeil nach links oder mit der seitlichen Zurück-Taste der Maus.

ui-failed-start = Das hat nicht geklappt

ui-category-adventure = Abenteuer

ui-category-cursed = Ungewöhnlich

ui-category-decoration = Dekoration

ui-category-economy = Wirtschaft

ui-category-equipment = Ausrüstung

ui-category-food = Essen

ui-category-game-mechanics = Spielmechaniken

ui-category-library = Bibliotheken

ui-category-magic = Magie

ui-category-management = Verwaltung

ui-category-minigame = Minispiele

ui-category-mobs = Kreaturen

ui-category-optimization = Optimierung

ui-category-social = Soziales

ui-category-storage = Lagerung

ui-category-technology = Technik

ui-category-transportation = Fortbewegung

ui-category-utility = Nützliches

ui-category-worldgen = Weltgenerierung

ui-sides-both-optional = im Spiel; auf dem Server optional

ui-sides-both = im Spiel und auf dem Server

ui-sides-client = nur im Spiel: [clientseitig](term-client-mod)

ui-sides-server = nur auf dem Server: [serverseitig](term-server-mod)

ui-sides-client-plain = nur im Spiel

ui-sides-server-plain = nur auf dem Server

ui-count-millions = { $whole },{ $tenth } Mio.

ui-count-thousands = { $n } Tsd.
ui-thousands = {"."}

ui-size-gb = { $whole },{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $day }. { $month ->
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
        [12] Dezember
       *[other] {""}
    }

ui-ago-now = gerade eben

ui-ago-minutes = vor { $n } { $n ->
        [one] Minute
       *[other] Minuten
    }

ui-ago-hours = vor { $n } { $n ->
        [one] Stunde
       *[other] Stunden
    }

ui-ago-days = vor { $n } { $n ->
        [one] Tag
       *[other] Tagen
    }

ui-files = { $n } { $n ->
        [one] Datei
       *[other] Dateien
    }

ui-size-mb-tenths = { $whole },{ $tenth } MB
ui-retry = Noch mal versuchen
ui-details = Details
ui-copy = Kopieren

ui-wait-skip = Nicht mehr warten
    .tip = Der Knopf geht dann sofort, die Frage bleibt. Das Warten lässt sich unter „{ setup-title }“ wieder einschalten.
