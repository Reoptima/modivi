history-title = Co zmienił Modivi
history-hint = Każdą zmianę można cofnąć: stare pliki czekają w kopiach.
history-reading = Czytam, co się zmieniało…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Nie ma tu jeszcze zmian, które można cofnąć.

history-total = Kopie zajmują { $size }

history-free = Zwolnij miejsce…
    .tip = Otworzy się „Miejsce na dysku”: tam można naraz usunąć wszystkie kopie starsze niż miesiąc
history-folder = Otwórz folder z kopiami


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = wspólne pliki z wpisem z { $when } — zajmują miejsce tylko raz

history-what-exactly = Co dokładnie: { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }
history-old = stary wpis: wrócą schowane pliki, a nowe wersje zostaną — resztę potem podpowie strona „Moja gra”
history-ai = Zrobiła to AI
history-undo = Przywróć jak było

history-delete-tip = Usuń kopię na zawsze. Tej zmiany nie da się już wtedy cofnąć.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Usuń kopię na zawsze: { $what }


history-step-on = włączono { $file }
history-step-off = wyłączono { $file }
history-step-replaced = zastąpiono { $file }

history-step-swapped = { $old }, zamiast niego { $new }
history-step-removed = schowano { $file }
history-step-added = dodano { $file }



history-files = { $act ->
        [updated] Zaktualizowano
        [added] Zainstalowano
        [removed] Schowano
        [off] Wyłączono
        [on] Włączono
       *[changed] Zmieniono
    }: { $what }

history-trim = Przycięcie świata „{ $world }”

history-settings = Zmieniono ustawienia modów: { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }
history-options = Zmieniono ustawienia gry
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Zmieniono { $what }
history-launcher = Zmieniono instalację gry w launcherze

history-world = { $act ->
        [added] Dodano świat „{ $name }”
        [removed] Schowano świat „{ $name }”
       *[changed] Przywrócono świat „{ $name }” z kopii
    }

history-mixed = Zmieniono { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }: { $parts }

history-undone = Przywrócono jak było: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
            [few] mody
           *[many] modów
        }
        [pack] { $n } { $n ->
            [one] paczka zasobów
            [few] paczki zasobów
           *[many] paczek zasobów
        }
        [shader] { $n } { $n ->
            [one] shader
            [few] shadery
           *[many] shaderów
        }
        [plugin] { $n } { $n ->
            [one] plugin
            [few] pluginy
           *[many] pluginów
        }
       *[datapack] { $n } { $n ->
            [one] paczka danych
            [few] paczki danych
           *[many] paczek danych
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
            [few] mody
           *[many] modów
        }
        [pack] { $n } { $n ->
            [one] paczka zasobów
            [few] paczki zasobów
           *[many] paczek zasobów
        }
        [shader] { $n } { $n ->
            [one] shader
            [few] shadery
           *[many] shaderów
        }
        [plugin] { $n } { $n ->
            [one] plugin
            [few] pluginy
           *[many] pluginów
        }
       *[datapack] { $n } { $n ->
            [one] paczka danych
            [few] paczki danych
           *[many] paczek danych
        }
    } — { $names }

history-what-file = { $kind ->
        [mod] mod
        [pack] paczka zasobów
        [shader] shader
        [plugin] plugin
       *[datapack] paczka danych
    } „{ $name }”

history-what-settings = ustawienia modów: { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }
history-what-options = ustawienia gry
history-what-launcher = instalacja gry w launcherze

history-what-world = świat „{ $name }”

history-what-mixed = { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }: { $parts }

history-part-mods = mody
history-part-packs = paczki zasobów
history-part-shaders = shadery
history-part-datapacks = paczki danych
history-part-plugins = pluginy
history-part-worlds = światy
history-part-settings = ustawienia modów
history-part-options = ustawienia gry
history-part-launcher = launcher
history-part-other = inne pliki



history-undo-what = { $what } — { $ago }
history-undo-note = Pliki, które pojawiły się po tej zmianie, nie zostaną usunięte: też trafią do kopii, a to też będzie można cofnąć.



history-delete-ask = Usunąć kopię na zawsze — { $size }?
    .text = Same mody, światy i ustawienia się nie zmienią. Ale tej zmiany nie da się już cofnąć.
history-delete-shared = Usunąć kopię na zawsze — zwolni się { $size }?
    .text = Część jej plików jest też we wpisie z { $when }: tam zostaną i ten wpis nadal będzie można cofnąć. Same mody, światy i ustawienia się nie zmienią, ale tej zmiany nie da się już cofnąć.
history-delete-go = { common-delete-forever }

history-unfinished = nie dokończono: Modivi zamknięto w trakcie zmian. „{ history-undo }” usunie też to, co zdążyło się zainstalować.

history-bulk-hint = — zaznacz, żeby cofnąć kilka naraz albo usunąć ich kopie

history-bulk-undo = Przywróć jak było ({ $n })
    .tip = Cofnąć zaznaczone zmiany po kolei, od najnowszej do najstarszej

history-bulk-delete = Usuń kopie ({ $n })
    .tip = Usunąć na zawsze kopie zaznaczonych zmian. Tych zmian nie da się już wtedy cofnąć.

history-undo-many = Cofnąć { $n } { $n ->
        [one] zmianę
        [few] zmiany
       *[many] zmian
    }?
    .note = Cofną się po kolei, od najnowszej do najstarszej. Jeśli którejś nie uda się cofnąć do końca, reszty nie ruszę, żeby nie pomieszać plików. Pliki, które pojawiły się po tych zmianach, nie zostaną usunięte: też trafią do kopii.

history-undo-task = Przywróć jak było: { $what }

history-delete-many = Usunąć na zawsze kopie { $n } { $n ->
        [one] zmiany
       *[other] zmian
    } — zwolni się { $size }?
    .text = Same mody, światy i ustawienia się nie zmienią. Ale tych zmian nie da się już cofnąć.
    .shared = Część ich plików jest też w innych wpisach: tam zostaną, a te wpisy nadal będzie można cofnąć. Same mody, światy i ustawienia się nie zmienią, ale tych zmian nie da się już cofnąć.

history-newer-change = Niektóre pliki zmieniły się ponownie. Przywrócenie tylko starej kopii może pozostawić dwie wersje w grze.

history-instance-limit = Wpis instancji zniknie z Modrinth App. Ponowne cofnięcie przywróci tylko pliki.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } z { $from } na { $to }
# The game's memory in GB, before and after.
history-said-memory = pamięć gry z { $from } na { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = ustawienia { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = ustawienia { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = ustawienia gry — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Zasięg symulacji
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Przywrócono wcześniejsze wersje: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Dlaczego: { $why }
