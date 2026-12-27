common-quote = „{ $text }”

common-list-sep = {", "}

common-close = Zamknij

common-cancel = Anuluj

common-back = Wstecz

common-stop = Zatrzymaj
common-pause = Pauza

common-beta = Beta
    .text = Ta sekcja jest nowa: działa, ale wciąż się zmienia i może mieć błędy.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Kolejność
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Szczegóły

common-memory-unknown = Nie udało się sprawdzić, ile pamięci ma komputer.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] „Zainstaluj klienta” („Install client”)
       *[other] „Install client”
    }
common-install-server = { $loader ->
        [NeoForge] „Zainstaluj serwer” („Install server”)
       *[other] „Install server”
    }

common-group-off = Masz, ale wyłączone — włączyć

common-close-game-first = Najpierw zamknij grę: przy zamykaniu sama zapisuje swoje ustawienia od nowa.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Jak w komputerze
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = z { $from } na { $to }

common-bulk-all = Zaznacz wszystkie

common-bulk-picked = Zaznaczono: { $n }

common-bulk-clear = Wyczyść zaznaczenie

# Undo or delete a backup that is no longer there.
common-backup-missing = Ta kopia jest niedostępna. Być może została usunięta lub zmiana została już cofnięta.

# Gallery and mod screenshots.
common-picture = Obrazek { $n } z { $total }

# Shared action on two pages.
common-delete-forever = Usuń na zawsze

# Shared action on two pages.
common-check-again = Sprawdź ponownie
