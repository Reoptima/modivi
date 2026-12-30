main-logo-tip = Modivi — od łacińskiego modus vivendi, „sposób na życie w zgodzie”: żeby mody się ze sobą dogadywały

main-help-tip = Jak korzystać z programu: krótki przewodnik

main-lang-tip = Język

main-tagline = porządek w modach i światach Minecraft

main-game = Gra
    .none = Nie znaleziono
    .tip = Instalacja, której mody sprawdza Modivi. Zwykle ta, w którą grałeś ostatnio.
    .tip-others = Którą instalację sprawdzać: z launchera Minecraft czy z innego launchera.

main-game-instance = { $name } ({ $launcher })

main-play = Graj
    .open = Gra jest otwarta

main-play-running = Gra jest już otwarta

main-play-lost = Otworzę { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] launcher Minecraft
    }. Ale na razie nie graj w { $place }: grano tam z „{ $name }”, a teraz go nie ma — wszystko z niego tam zniknie. Jak to naprawić — na stronie „Moja gra”.

main-play-errors = Otworzę { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] launcher Minecraft
    }. Ale najpierw napraw { $n } { $n ->
        [one] błąd
        [few] błędy
       *[many] błędów
    } na stronie „Moja gra” — przez { $n ->
        [1] niego
       *[other] nie
    } gra może się nie uruchomić.

main-play-ready = { $launcher ->
        [prism] Otworzę Prism Launcher — tam uruchom instancję „{ $game }”
        [modrinth] Otworzę Modrinth App — tam uruchom instancję „{ $game }”
        [curseforge] Otworzę CurseForge App — tam uruchom instancję „{ $game }”
        [atlauncher] Otworzę ATLauncher — tam uruchom instancję „{ $game }”
       *[official] Otworzę launcher Minecraft — tam naciśnij „Graj”
    }

main-launcher-opening = Otwieram { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] launcher Minecraft
    }…

main-launcher-failed = { $launcher ->
        [prism] Nie udało się otworzyć programu Prism Launcher
        [modrinth] Nie udało się otworzyć programu Modrinth App
        [curseforge] Nie udało się otworzyć programu CurseForge App
        [atlauncher] Nie udało się otworzyć programu ATLauncher
       *[official] Nie udało się otworzyć launchera Minecraft
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Launchera Minecraft
    } nie ma na tym komputerze. Otwórz go sam.

main-refresh = Sprawdź ponownie
    .tip = Jeszcze raz przejrzyj pliki i aktualizacje

main-checked = { $n ->
        [0] Na razie nie ma czego sprawdzać
        [one] Sprawdzono { $n } plik w { $whole },{ $tenths } s
        [few] Sprawdzono { $n } pliki w { $whole },{ $tenths } s
       *[many] Sprawdzono { $n } plików w { $whole },{ $tenths } s
    }

main-offline = Brak połączenia z Modrinth — nie sprawdzono aktualizacji
main-offline-down = Modrinth teraz nie działa — nie sprawdzono aktualizacji
main-offline-closed = Modrinth nie wpuszcza z tej sieci — nie sprawdzono aktualizacji
main-offline-busy = Modrinth prosi, żeby poczekać minutę — nie sprawdzono aktualizacji
main-offline-old = Modrinth nie odpowiada już tej wersji Modivi — zaktualizuj Modivi
main-offline-clock = Wygląda na to, że zegar komputera źle chodzi — nie sprawdzono aktualizacji
main-offline-swapped = Coś przechwytuje połączenie z Modrinth (antywirus, sieć w szkole lub w pracy) — nie sprawdzono aktualizacji
main-offline-remembered = Mody są pokazane tak, jak znał je Modrinth { $ago }.

main-nav-home = Moja gra

main-nav-build = Moje mody

main-nav-catalog = Znajdź nowe

main-nav-crashes = Crashe

main-nav-more = Więcej

main-running = Gra jest teraz otwarta
    .text = Możesz instalować i aktualizować: wszystko trafi na miejsce, gdy zamkniesz grę.

main-loading = Sprawdzam, co masz zainstalowane…

main-loader = Zaktualizować { $loader } do { $version }?
    .ok = Zaktualizuj
    .note = Zrobię to samo co instalator { $name }: dodam nową wersję i przełączę na nią twoją instalację w launcherze. Mody zostaną na miejscu.
    .note-own = Zamienię w pliku tej wersji tylko części { $name }, reszta zostanie bez zmian. Nowy loader dostaną wszystkie instalacje, które uruchamiają tę wersję. Twoje mody zostaną na swoim miejscu.

main-memory = Dać grze { $gb } GB pamięci?
    .ok = Ustaw
    .note = Zmienię w twojej instalacji w launcherze Minecraft tylko pamięć (w polu „[Argumenty JVM](term-jvm-args)” — liczba po -Xmx). Reszta zostanie bez zmian.

main-close-launcher = Zamknij wcześniej launcher Minecraft, bo inaczej może nadpisać swoje ustawienia. Wszystko można cofnąć w oknie „{ history-title }”.

main-update-files = { $kind ->
        [mods] Zaktualizować { $n } { $n ->
            [one] mod
            [few] mody
           *[many] modów
        }?
        [packs] Zaktualizować { $n } { $n ->
            [one] paczkę zasobów
            [few] paczki zasobów
           *[many] paczek zasobów
        }?
        [shaders] Zaktualizować { $n } { $n ->
            [one] shader
            [few] shadery
           *[many] shaderów
        }?
        [datapacks] Zaktualizować { $n } { $n ->
            [one] paczkę danych
            [few] paczki danych
           *[many] paczek danych
        }?
       *[files] Zaktualizować { $n } { $n ->
            [one] plik
            [few] pliki
           *[many] plików
        }?
    }
    .ok = Zaktualizuj
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Przed zamianą Modivi sprawdzi pobrany plik i włączone mody. Jeśli pojawi się nowy konflikt lub nie uda się ukończyć kontroli, mod pozostanie bez zmian.
main-back-files = { $n ->
        [1] Wrócić do starej wersji?
       *[other] Wrócić do starych wersji { $n } plików?
    }
    .ok = Wróć

main-remove-files = Schować { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }?
    .ok = Schowaj

main-remove-some = Schować zaznaczone ({ $n })?

main-off-files = Wyłączyć { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }?
    .ok = Mimo to wyłącz

main-needed-by = Od „{ $name }” zależą: { $users }. Bez niego przestaną działać.

main-worlds-risk = W { $place } grano z „{ $name }”. Jeśli wejdziesz tam bez niego, wszystko, co z niego tam jest (budowle, przedmioty, stworzenia), zniknie na zawsze. Dopóki tam nie wchodzisz, nic nie jest stracone: mod można przywrócić.

main-update-line = { $name }: z { $from } do { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = Wprowadzić { $n } { $n ->
        [one] zmianę
        [few] zmiany
       *[many] zmian
    }?
    .ok = Wprowadź
main-group-off = Modivi nie naprawi ich sam — można je wyłączyć
main-changes-left = { $n ->
        [one] Jeszcze { $n } problem nie ma przycisku: co zrobić, mówi sam problem w „{ main-nav-home }”.
        [few] Jeszcze { $n } problemy nie mają przycisku: co zrobić, mówi każdy z nich w „{ main-nav-home }”.
       *[many] Jeszcze { $n } problemów nie ma przycisku: co zrobić, mówi każdy z nich w „{ main-nav-home }”.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Schowaj „{ $name }” ({ $file })
main-change-off = Wyłącz „{ $name }”
main-change-on = Włącz „{ $name }”
# $to: the new version (may end with a mark like " (beta)").
main-change-update = Zaktualizuj „{ $name }” do { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Zmień plik ustawień { $file }
main-change-other = Inna poprawka

main-switch-stopped = Modów nie ruszano: launcher został na poprzedniej wersji gry

main-failed-error = Nie udało się: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = mody { $mods }, biblioteki { $libraries }, paczki zasobów { $packs }, shadery { $shaders }, paczki danych { $datapacks }, na Modrinth { $known }

main-check-offline = Modrinth niedostępny: { $error }

main-check-error = BŁĄD

main-check-warning = UWAGA

main-check-info = INFO

main-check-update = AKTUALIZ

main-check-crash = CRASH

main-check-page = Strona moda: { $url }
main-check-site = Strona { $loader }: { $url }

main-check-not-in-all = nie wchodzi do „Zaktualizuj wszystko”

main-check-came-back = już znikał i wracał

main-check-quiet = nie powtórzył się: gier bez crasha po nim — { $n }

main-check-suspects = podejrzane: { $names }

main-check-changed = zmieniło się od gry { $game }: { $list }

main-check-unchanged = zmieniło się od gry { $game }: nic

main-check-button = przycisk

main-task-install = Zainstaluj { $name }
main-task-installs = Zainstaluj { $n } { $n ->
    [one] mod
    [few] mody
   *[many] modów
}
main-task-updates = Zaktualizuj { $n } { $n ->
    [one] mod
    [few] mody
   *[many] modów
}
main-task-undo = Przywróć jak było
main-task-changes = { $n } { $n ->
    [one] zmiana
    [few] zmiany
   *[many] zmian
}
main-why-version = To było dla wersji gry { $was }, a teraz jest zainstalowana { $now }. Zajrzyj na listę modów: będą tam aktualizacje dla nowej wersji.

main-play-after = Najpierw zainstaluję to, co jest w kolejce, a potem sam otworzę launcher.
main-play-after-set = Gra otworzy się sama, gdy wszystko się zainstaluje. Kliknij jeszcze raz, a nie otworzę.
main-game-named = Instalacja: { $game }
main-why-needed = „{ $name }” jest teraz potrzebny dla: { $users }. Jeśli mimo to chcesz go schować, kliknij jeszcze raz „{ pages-remove }” na liście modów.

main-task-new-install = Utwórz instalację „{ $name }”

main-why-copies-before = Świat nie został wcześniej skopiowany, więc dalej nic nie zmieniono.
main-why-undo-before = Zmiany przed tą nie udało się cofnąć do końca, więc reszty nie ruszam — inaczej pliki się pomieszają. Niecofnięte: { $n } { $n ->
        [one] zmiana
        [few] zmiany
       *[many] zmian
    }. Można je cofnąć jeszcze raz w oknie „{ history-title }”.

main-task-key = Zmień przypisanie klawisza

main-task-distance = Zmień odległość renderowania i symulacji

main-task-move = Przejście na Minecraft { $mc }
main-task-copy-world = Kopia świata „{ $name }”
main-task-world-back = Świat „{ $name }” z kopii
main-worlds-stopped = Nie przywracałem światów z kopii: najpierw trzeba przywrócić całą resztę
