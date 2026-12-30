## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Można zaktualizować
# While it is not checked which of them go in.
updating-list = Aktualizacje
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Potrzebne razem z nim
       *[other] Potrzebne razem z nimi
    }
updating-held = Nie można zaktualizować przez konflikt
updating-stuck = { $what ->
        [new] Teraz nie można zainstalować
       *[old] Teraz nie można zaktualizować
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Wyszła { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } na { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = razem z: { $names }
updating-refuses = nie działa z „{ $name }” { $version }
updating-refused = „{ $name }” { $version } nie działa z tą wersją
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] „{ $name }” { $version } używa części tego moda, których nie ma w tej wersji
       *[0] „{ $name }” { $version } używa części tego moda, których nie ma w tej wersji, i może działać z błędami
    }
updating-needs = { $what ->
        [new] potrzebny mod „{ $name }”, a jego teraz nie można zainstalować
       *[old] potrzebna nowa wersja „{ $name }”
    }
# Under a new mod that is here already.
updating-twice = już zainstalowany: „{ $name }” { $version }
updating-unread = Niesprawdzone: nie udało się odczytać pliku
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Sprawdzone nie do końca: części pliku nie udało się odczytać z wyprzedzeniem
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Sprawdzone nie do końca: potrzebny jest „{ $name }”, a nie odczytano go w całości
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] paczka zasobów
        [shader] shader
       *[datapack] paczka danych
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = nowy mod, potrzebny dla: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Zainstaluj { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Tego moda jeszcze nie masz. Jego opis się nie wczytał.
# Over it: a mod that is not here yet.
updating-about = Co to za mod: { $name }
# The title when not one can be updated.
updating-none = Na razie nie można zaktualizować
updating-checking = { $what ->
        [new] Sprawdzam, czy to działa z twoimi pozostałymi modami…
       *[old] Sprawdzam, co można zaktualizować razem…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Nie udało się sprawdzić, czy to działa z twoimi pozostałymi modami: { $error }
       *[old] Nie udało się sprawdzić, co można zaktualizować: { $error }
    }
updating-fine = { $what ->
        [new] Sprawdzone: z tego, co piszą same mody, nic się nie zepsuje.
       *[old] Sprawdzone: z tego, co piszą same mody, po aktualizacji nic się nie zepsuje.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] Jeśli zainstalujesz wszystko, co zaznaczone, gra się nie uruchomi: tak piszą same mody.
       *[old] Jeśli zaktualizujesz wszystko, co zaznaczone, gra się nie uruchomi: tak piszą same mody.
    }
# $errors: what went wrong, several joined.
updating-not-read = Nie udało się odczytać wszystkich plików: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Gdy pliki się pobiorą, sprawdzę je w całości. Jeśli znajdę problem, niczego nie zamienię i powiem o nim.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = { $n ->
        [1] Potrzebny też mod
       *[other] Potrzebne też
    }: { $names }. Bez { $n ->
        [1] tego moda
       *[other] tych modów
    } nie da się zaktualizować tego, co wybrane, więc zaznaczenie już jest.
updating-said-on = { $what ->
        [new] Zaznaczono też: { $names }. „{ $name }” można zainstalować tylko razem z { $n ->
                [1] tym modem
               *[other] tymi modami
            }.
       *[old] Zaznaczono też: { $names }. „{ $name }” można zaktualizować tylko razem z { $n ->
                [1] tym modem
               *[other] tymi modami
            }.
    }
updating-said-off = Odznaczono też: { $names }. Bez nowej wersji „{ $name }” nie da się zaktualizować { $n ->
        [1] tego moda
       *[other] tych modów
    }.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Zaznaczono też: { $names }. „{ $name }” jest potrzebny tylko razem z tym.
updating-said-without = { $what ->
        [new] Bez zaznaczenia „{ $name }” nie da się zainstalować: { $names }. To też odznaczono.
       *[old] Bez „{ $name }” nie da się zaktualizować: { $names }. To też odznaczono.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Odznaczono też: { $names }. Bez reszty nie jest to potrzebne.
# The card on the right. $n: how many updates.
updating-card = Przez konflikt nie można teraz zaktualizować: { $n }
    .text = Nowe wersje tych modów nie działają z tym, co masz zainstalowane. Jeśli zaktualizujesz choć jeden, gra się nie uruchomi. Gdy wyjdą wersje bez konfliktu, znów zaproponuję aktualizację.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Konflikt z modem:
       *[other] Konflikt z modami:
    }
# Under such a mod. $n: how many updates.
updating-holds = blokuje aktualizacje: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Jest jego wersja alfa { $version }, która według opisu pasuje.
       *[beta] Jest jego wersja beta { $version }, która według opisu pasuje.
    } Takie wersje proponuję, jeśli wybierzesz je w „{ setup-title }” → „{ setup-channel-title }”.
updating-blocker-needed = Inne mody potrzebują tego moda, więc nie można go wyłączyć
updating-blocker-both = { $what ->
        [new] Przeszkadza nie tylko ten mod
       *[old] Te aktualizacje blokuje nie tylko ten mod
    }
# The button beside it.
updating-off = Wyłącz i zaktualizuj { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = zostanie wyłączony
updating-keep = Nie wyłączaj
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Teraz nie można zaktualizować: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Kliknij mod po lewej — tutaj pokażę, co to za mod albo co w nim nowego.
       *[old] Kliknij nazwę po lewej — tutaj pokażę, co nowego.
    }
# At the bottom, beside the buttons.
updating-back = Wszystko można cofnąć w oknie „{ history-title }”
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Nowe mody
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = { $n ->
        [1] Zaktualizują się razem z nim
       *[other] Zaktualizują się razem z nimi
    }
# Under one of them, small. $names: the mods that need it.
updating-wanted = nowa wersja potrzebna dla: { $names }
