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
updating-stuck = Teraz nie można zaktualizować
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [mają mniej niż dobę](term-fresh), więc nie są zaznaczone
    .ticked = [mają mniej niż dobę](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } { $n ->
        [one] bez zaznaczenia: [ma mniej niż dobę](term-fresh)
        [few] bez zaznaczenia: [mają mniej niż dobę](term-fresh)
       *[many] bez zaznaczenia: [mają mniej niż dobę](term-fresh)
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Wyszła { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } na { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = razem z: { $names }
updating-refuses = nie działa z „{ $name }” { $version }
updating-refused = „{ $name }” { $version } nie działa z tą wersją
updating-needs = potrzebna nowa wersja „{ $name }”
updating-unread = Niesprawdzone: nie udało się odczytać nowej wersji
# The title when not one can be updated.
updating-none = Na razie nie można zaktualizować
updating-checking = Sprawdzam, co można zaktualizować razem…
# $error: what went wrong.
updating-failed = Nie udało się sprawdzić, co można zaktualizować: { $error }
updating-fine = Sprawdzone: z tego, co piszą same mody, po aktualizacji nic się nie zepsuje.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Jeśli zaktualizujesz wszystko, co zaznaczone, gra się nie uruchomi: tak piszą same mody.
# $errors: what went wrong, several joined.
updating-not-read = Nie udało się odczytać wszystkich nowych wersji: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Potrzebne też: { $names }. Bez { $n ->
        [1] tego moda
       *[other] tych modów
    } nie da się zaktualizować tego, co wybrane, więc zaznaczenie już jest.
updating-said-on = Zaznaczono też: { $names }. „{ $name }” można zaktualizować tylko razem z { $n ->
        [1] tym modem
       *[other] tymi modami
    }.
updating-said-off = Odznaczono też: { $names }. Bez nowej wersji „{ $name }” nie da się zaktualizować { $n ->
        [1] tego moda
       *[other] tych modów
    }.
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
updating-blocker-needed = Inne mody potrzebują tego moda, więc nie można go wyłączyć
updating-blocker-both = Te aktualizacje blokuje nie tylko ten mod
# The button beside it.
updating-off = Wyłącz i zaktualizuj { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = zostanie wyłączony
updating-keep = Nie wyłączaj
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Teraz nie można zaktualizować: { $n }
# On the right until a mod is picked.
updating-pick = Kliknij mod po lewej — tutaj pokażę, co w nim nowego.
# At the bottom, beside the buttons.
updating-back = Wszystko można przywrócić w oknie „{ history-title }”
