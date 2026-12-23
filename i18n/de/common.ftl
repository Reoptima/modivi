common-quote = „{ $text }“

common-list-sep = {", "}

common-close = Schließen

common-cancel = Abbrechen

common-back = Zurück

common-stop = Anhalten
common-pause = Pause

common-beta = Beta
    .text = Dieser Bereich ist neu: Er funktioniert, ändert sich aber noch und kann Fehler haben.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Reihenfolge
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Mehr dazu

common-memory-unknown = Ich konnte nicht herausfinden, wie viel Speicher der Computer hat.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] „Client installieren“ („Install client“)
       *[other] „Install client“
    }
common-install-server = { $loader ->
        [NeoForge] „Server installieren“ („Install server“)
       *[other] „Install server“
    }

common-group-off = Hast du, aber ausgeschaltet – einschalten

common-close-game-first = Schließ zuerst das Spiel: Es schreibt seine Einstellungen beim Schließen selbst neu.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Wie am Computer
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = von { $from } auf { $to }

common-bulk-all = Alle auswählen

common-bulk-picked = Ausgewählt: { $n }

common-bulk-clear = Auswahl aufheben

# Undo or delete a backup that is no longer there.
common-backup-missing = Diese Sicherung ist nicht verfügbar. Vielleicht wurde sie gelöscht oder die Änderung schon rückgängig gemacht.

# Gallery and mod screenshots.
common-picture = Bild { $n } von { $total }

# Shared action on two pages.
common-delete-forever = Endgültig löschen

# Shared action on two pages.
common-check-again = Erneut prüfen
