pages-remove = Schowaj

pages-switch-on = Włącz
    .tip = Włącz z powrotem. Plik nigdzie nie zniknął — po prostu znów zacznie działać.

pages-switch-off = Wyłącz
    .tip = Wyłącz bez usuwania pliku. Włączysz go z powrotem tym samym przełącznikiem.

pages-other-versions = Inne wersje

pages-update = Zaktualizuj{ $tag }

pages-new-version-tip = Nowa wersja: { $version }

pages-try-off-tip = Wyłączę, nie usuwając. Crash zniknął — to znaczy, że chodzi o niego. Włączyć z powrotem można jednym przyciskiem.

pages-pill-off = wyłączone

pages-pill-gone = usunięte z Modrinth

pages-pill-unknown = nie z Modrinth

pages-opens-in-browser = Otworzy się w przeglądarce

pages-tab-mods = Mody

pages-tab-mods-about = Mody dodają do gry nowe rzeczy. Kliknij mod — otworzy się jego strona z obrazkami i opisem.

pages-tab-libraries = Biblioteki

pages-tab-libraries-about = Biblioteki: same nic nie dodają, ale bez nich inne mody nie działają.

pages-tab-packs = Paczki zasobów

pages-tab-packs-about = Zmieniają obrazki i dźwięki. Włączone teraz w grze mają zielony przełącznik po prawej.

pages-tab-shaders = Shadery

pages-tab-shaders-about = Dają ładne światło i cienie (potrzebny jest mod Iris). Włączony może być tylko jeden.

pages-tab-datapacks = Paczki danych

pages-tab-datapacks-about = Żyją wewnątrz światów — każdy świat ma swoje. Włącza się je w samej grze (przy tworzeniu świata albo poleceniem /datapack).

pages-tab-crashes-about = Rozbieram raporty o crashach: co się zepsuło, jakie mody są zamieszane i co spróbować. Takie same crashe są zebrane razem.

pages-tab-upgrade = Nowa wersja gry

pages-tab-upgrade-about = Zamierzasz zaktualizować Minecraft? Sprawdź wcześniej, które mody wyszły już na nową wersję — a gdy zechcesz, przejdź na nią jednym przyciskiem.

pages-state-errors = Gra może się nie uruchomić

pages-state-errors-text = Znaleziono { $n } { $n ->
        [one] problem
        [few] problemy
       *[many] problemów
    }. { $how ->
        [all] { $n ->
            [1] Po prawej jest przycisk, który to naprawi.
           *[other] Przy każdym po prawej jest przycisk, który to naprawi.
        }
        [off] Przy każdym po prawej jest przycisk. Czego Modivi nie naprawi sam, to przycisk wyłączy: mod zostanie na miejscu i można go znowu włączyć.
       *[some] Gdzie po prawej jest przycisk, tam on to naprawi. Przy pozostałych sam problem mówi, co zrobić.
    }

pages-state-crashed = Gra niedawno crashowała

pages-state-crashed-text = Zajrzyj do sekcji „Crashe”: jest tam wyjaśnienie — co się zepsuło, kto jest zamieszany i co spróbować.

pages-state-warns = Jest co poprawić

pages-state-warns-text = { $how ->
        [some] Gra pewnie się uruchomi, ale kilka rzeczy lepiej naprawić.
       *[other] Gra pewnie się uruchomi, ale kilka rzeczy lepiej naprawić: przy każdym problemie poniżej jest przycisk.
    }
pages-off-tip = Modivi nie naprawi tego sam. Mod zostanie wyłączony, a plik zostanie na miejscu: włączysz go z powrotem przełącznikiem w „{ main-nav-build }”.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Nie znaleziono gry
pages-state-missing-text = Wybierz wersję Minecrafta w launcherze i uruchom ją co najmniej raz.
pages-state-ok = Wszystko gotowe do gry

pages-state-ok-text = Gra powinna uruchomić się bez niespodzianek.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Uruchomi się zwykły Minecraft: mody zostaną w folderze i nie będą działać.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Nie ma uszkodzonych plików. Modivi nie wie, czego brakuje modom do Minecrafta 1.12 i starszych: w samych modach nie zawsze jest to zapisane.

pages-home-play = Graj

pages-home-play-anyway = Graj mimo to

pages-home-fix-all = Napraw wszystko
    .tip = Zastosuję dostępne poprawki z pominięciem przypiętych modów i zmian w kolejce.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Napraw

pages-home-crash-look = Zobacz crash

pages-home-todo = Co zrobić

pages-home-crash = Gra wysypała się { $when }
    .text = Wyjaśnienie jest już gotowe: co się zepsuło i co spróbować.
    .button = Zobacz

pages-ups-new = Wyszły nowe wersje: { $n }
    .text = Przed aktualizacją sprawdzę, które z nich pasują do pozostałych modów.
    .button = Sprawdź i zaktualizuj
pages-ups-can = { $kind ->
        [mods] Można zaktualizować { $n } { $n ->
            [one] mod
            [few] mody
           *[many] modów
        }
        [packs] Można zaktualizować { $n } { $n ->
            [one] paczkę zasobów
            [few] paczki zasobów
           *[many] paczek zasobów
        }
        [shaders] Można zaktualizować { $n } { $n ->
            [one] shader
            [few] shadery
           *[many] shaderów
        }
        [datapacks] Można zaktualizować { $n } { $n ->
            [one] paczkę danych
            [few] paczki danych
           *[many] paczek danych
        }
       *[files] Można zaktualizować { $n } { $n ->
            [one] plik
            [few] pliki
           *[many] plików
        }
    }
    .text = { $held ->
        [0] To nieobowiązkowe. Przed aktualizacją pokażę, co nowego.
        [one] Jeszcze { $held } nowa wersja na razie nie pasuje do pozostałych modów.
        [few] Jeszcze { $held } nowe wersje na razie nie pasują do pozostałych modów.
       *[many] Jeszcze { $held } nowych wersji na razie nie pasuje do pozostałych modów.
    }
    .button = Zaktualizuj { $n }
pages-ups-held = Nowe wersje, które na razie nie pasują: { $n }
    .text = Nie działają z innymi twoimi modami. Gdy wyjdzie coś nowego, sprawdzę ponownie.
    .button = Dlaczego?
    .tip = Pokażę, które mody przeszkadzają i co można zrobić
pages-ups-look = Zobacz
pages-held = Nowa wersja na razie nie pasuje
    .tip = Wersja { $version } nie działa z innymi twoimi modami. Kliknij, a pokażę dlaczego.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = Wybrano { $n } z { $all } aktualizacji
    .text = Przed aktualizacją pokażę, co nowego.
    .button = Zaktualizuj wybrane ({ $n })

pages-home-worlds = Twoje światy
    .about = Każdy świat pamięta, jakich modów potrzebuje
    .folder = Folder świata: „{ $folder }”

pages-home-played = Grano { $when }

pages-home-world-open = Edytuj / sprawdź
pages-home-world-ok = Wszystkie mody są na miejscu
    .tip = Wszystkie mody, z którymi grano w tym świecie, są zainstalowane i włączone.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Potrzebne mody
    .tip = Nie wchodź do tego świata bez modów: wszystko, co z nich pochodzi, tam zniknie. Najpierw wybierz u góry wersję gry z modami.

pages-home-world-lacking = Brakuje { $n } { $n ->
        [one] moda
       *[many] modów
    }
    .tip = Na razie nie wchodź do tego świata: wszystko z tych modów tam zniknie. Potrzebne: { $names }. Przycisk, który to naprawi, jest wyżej, w „Co zrobić”.

pages-home-last = { $what } — { $when }

pages-home-undo = Przywróć
    .tip = Przywróć jak było. Najpierw pokażę, co dokładnie wróci.

pages-home-history = Cała historia

pages-build-about = Wszystko, co jest w grze { $game }

pages-build-add = Dodaj nowe
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod z pliku…
    .tip = Zainstaluję twój własny mod z pliku .jar — na przykład pobranego ze strony autora. Najpierw go sprawdzę i dopiero potem zapytam. Plik można też przeciągnąć do okna.
pages-build-file-pack = Paczka zasobów z pliku…
    .tip = Zainstaluję paczkę zasobów z pliku .zip — na przykład pobranego ze strony autora. Twój plik zostanie na swoim miejscu. Plik można też przeciągnąć do okna.
pages-build-file-shader = Shader z pliku…
    .tip = Zainstaluję shader z pliku .zip — na przykład pobranego ze strony autora. Twój plik zostanie na swoim miejscu. Plik można też przeciągnąć do okna.

pages-show-updates-n = Z aktualizacjami · { $n }

pages-update-all = Zaktualizuj wszystko ({ $n })
    .tip = Zaktualizuję włączone pliki na tej karcie. Najpierw pokażę nowości.

pages-libraries-fold = Biblioteki · { $n }
    .show = Pokaż
    .hide = Ukryj

pages-notes = Tylko do wiadomości: możesz nie ruszać

pages-notes-hint = Zaznacz to, co chcesz schować: można kilka naraz

pages-notes-unused = Zbędne biblioteki
    .count = { $n } { $n ->
        [one] zbędna biblioteka
        [few] zbędne biblioteki
       *[many] zbędnych bibliotek
    }
    .why = Są dla innych modów, ale teraz nikt z nich nie korzysta. Można je schować.

pages-notes-unknown = Mody spoza Modrinth
    .count = { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    } spoza Modrinth
    .why = Pochodzą z CurseForge, GitHub lub ze strony autora? Wtedy wszystko w porządku. Jeśli nie wiesz, skąd są — lepiej je schowaj.

pages-notes-old = Dawno nieaktualizowane
    .count = { $n } { $n ->
        [one] dawno nieaktualizowany
        [few] dawno nieaktualizowane
       *[many] dawno nieaktualizowanych
    }
    .why = Dopóki działają, wszystko w porządku. Jeśli przestaną, zamiennik pomoże znaleźć przycisk „{ care-similar }”.

pages-notes-rest = Pozostałe
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] uwaga
            [few] uwagi
           *[many] uwag
        }
       *[no] i jeszcze { $n }
    }

pages-notes-years = Ponad { $years ->
        [1] rok
        [few] { $years } lata
       *[other] { $years } lat
    } temu

pages-notes-archived = Autorzy już go nie rozwijają

pages-notes-folder = Folder „{ $folder }” w folderze „{ $mods }”
    .why = { $n ->
        [one] Leży w nim { $n } mod
        [few] Leżą w nim { $n } mody
       *[many] Leży w nim { $n } modów
    }: gra nie wczytuje modów z podfolderów

pages-notes-loader = Wyszedł { $loader } { $version }
    .why = Masz { $have }.{ $how ->
        [launcher] {" "}Instaluje go program { $launcher }: aktualizować można w ustawieniach instancji.
        [own] {" "}Wygląda na to, że tę wersję gry ustawiano ręcznie, więc Modivi jej nie zmienia: instalator doda obok nową, bez tutejszych dodatków.
       *[here] {""}
    } Nie trzeba aktualizować, ale niektóre nowe mody go wymagają

pages-notes-format = { $kind ->
        [data] Paczka danych świata „{ $world }” dla innej wersji gry: może nie działać. Teraz wyłączona
       *[pack] Dla innej wersji gry: część obrazków może wyglądać źle. Teraz wyłączone
    }

pages-notes-over = Zastępuje { $n } { $n ->
        [one] obrazek
        [few] obrazki
       *[many] obrazków
    } z „{ $other }”. To normalne — tak działają paczki

pages-notes-server = Potrzebny tylko na serwerach: w zwykłej grze nic nie robi
pages-notes-clash = Może źle działać razem z „{ $other }” — tak pisze autor jednego z nich
pages-notes-stray = Leży w folderze „{ $folder }”. Gra go nie potrzebuje, ale w niczym nie przeszkadza
pages-notes-gone = Włączona w grze, ale pliku nie ma. Przy uruchomieniu gra sama usunie ją z listy

pages-notes-similar-tip = Otworzę stronę moda w miejscu, gdzie są podobne mody

pages-remove-tip = { $n ->
    [1] Plik nie zostanie usunięty — można go przywrócić w oknie „{ history-title }”
   *[other] Pliki nie zostaną usunięte — można je przywrócić w oknie „{ history-title }”
}

pages-issue-mod-page = Witryna moda

pages-issue-mod-page-tip = Otworzę w przeglądarce stronę podaną w samym pliku moda:
    { $url }

pages-issue-loader-site = Strona { $loader }

pages-issue-loader-site-tip = Otworzę w przeglądarce stronę { $loader }. Pobierz tam instalator, uruchom go i wybierz { $place ->
        [server] { common-install-server }, a potem folder tego serwera. Instalator ostrzeże, że nie jest pusty: tak ma być
       *[game] { common-install-client }
    }. Twoje mody zostaną na swoim miejscu.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Otworzę w przeglądarce stronę { $loader }. Pobierz tam instalator i uruchom go: nowa wersja pojawi się w launcherze obok tej. Twoje mody zostaną na swoim miejscu.
    { $url }

pages-search-hint = { $tab ->
    [packs] Szukaj w paczkach zasobów ({ $keys })
    [shaders] Szukaj w shaderach ({ $keys })
    [datapacks] Szukaj w paczkach danych ({ $keys })
   *[mods] Szukaj w modach ({ $keys })
}
pages-found = Pokazano { $shown } z { $all }
pages-found-layout = Pokazano { $shown } z { $all }. Chyba był włączony inny układ klawiatury — szukam „{ $query }”.

pages-show-all = Wszystkie

pages-show-updates = Z aktualizacjami

pages-show-off = Wyłączone

pages-show-unknown = Nie z Modrinth

pages-mismatch = Jeden mod wymaga innej wersji Minecrafta.
pages-clash = Dwa mody nie działają razem.
pages-separate = Zwykła aktualizacja. Problem z { $name } pozostanie.
pages-problems = Z problemami
pages-no-problems = Nie znaleziono problemów
pages-sort-problems = Najpierw problemy
pages-review = Sprawdź
pages-later = Na później
pages-sort-name = Wg nazwy

pages-sort-newest = Najnowsze na górze

pages-sort-biggest = Największe na górze
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Widok

pages-view-list = Zwykła lista

pages-view-series = Serie i dodatki

pages-view-authors = Wg autorów

pages-view-categories = Wg kategorii

pages-bulk-hint = — zaznacz pola, żeby włączyć, wyłączyć lub zaktualizować kilka naraz

pages-bulk-update = Zaktualizuj ({ $n })

pages-empty-none = { $tab ->
    [packs] Nie ma jeszcze paczek zasobów
    [shaders] Nie ma jeszcze shaderów
    [datapacks] Nie ma jeszcze paczek danych
   *[mods] Nie ma jeszcze modów
}
pages-empty-find = { $tab ->
    [packs] Znajdź paczki zasobów
    [shaders] Znajdź shadery
    [datapacks] Znajdź paczki danych
   *[mods] Znajdź mody
}
pages-empty-found = { $tab ->
    [packs] Wśród paczek zasobów nie ma „{ $query }”
    [shaders] Wśród shaderów nie ma „{ $query }”
    [datapacks] Wśród paczek danych nie ma „{ $query }”
   *[mods] Wśród modów nie ma „{ $query }”
}
    .text = Sprawdź, jak to jest napisane, albo poszukaj czegoś nowego na Modrinth.
pages-empty-found-in = { $tab ->
    [packs] Wśród paczek zasobów „{ $filter }” nie ma „{ $query }”
    [shaders] Wśród shaderów „{ $filter }” nie ma „{ $query }”
    [datapacks] Wśród paczek danych „{ $filter }” nie ma „{ $query }”
   *[mods] Wśród modów „{ $filter }” nie ma „{ $query }”
}
pages-empty-show = { $show ->
    [updates] Brak aktualizacji — wszystko tu jest aktualne
    [off] Nic nie jest wyłączone — wszystko tu jest włączone
   *[unknown] Wszystko tu jest z Modrinth
}
pages-empty-show-all = Pokaż wszystko
pages-empty-all = { $tab ->
    [packs] Szukaj we wszystkich paczkach zasobów ({ $n })
    [shaders] Szukaj we wszystkich shaderach ({ $n })
    [datapacks] Szukaj we wszystkich paczkach danych ({ $n })
   *[mods] Szukaj we wszystkich modach ({ $n })
}
pages-empty-clear = Wyczyść wyszukiwanie
pages-empty-catalog = Szukaj „{ $query }” na Modrinth

pages-group-world = Świat „{ $name }”

pages-group-series = Seria „{ $name }”

pages-group-addons = „{ $name }” i dodatki

pages-group-other-authors = Pozostali autorzy

pages-group-no-category = Bez kategorii

pages-group-alone = Osobno

pages-row-spare = zbędna kopia: obok jest { $version } — gra użyje tylko jednej
pages-row-not-mod = nie wygląda na mod — gra go nie wczyta
pages-row-not-mod-why = nie wygląda na mod — gra go nie wczyta ({ $why })

pages-row-unused = teraz nikt go nie potrzebuje

pages-row-needed = potrzebny dla: { $names }

pages-row-remove-tip = Schowam do kopii zapasowej — można przywrócić w oknie „{ history-title }”
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = Nie było crashów

pages-crashes-none-text = Jeśli wystąpi crash, pojawi się tu, co się zepsuło, jakie mody są w to zamieszane i co spróbować.

pages-crashes-calm = Teraz jest spokojnie

pages-crashes-calm-text = Ostatnie crashe już się nie powtarzały. Poniżej — co się wtedy stało, na wszelki wypadek.

pages-crashes-fresh = Gra niedawno crashowała: { $n } { $n ->
        [one] przyczyna
        [few] przyczyny
       *[many] przyczyn
    }

pages-crashes-fresh-text = Takie same crashe są zebrane razem. Przy każdym: co się zepsuło, jakie mody są zamieszane i co spróbować.

pages-crashes-old = Stare crashe — już się nie powtarzały ({ $n })
pages-crashes-new = Gra wysypała się. Co się zepsuło i co spróbować — w sekcji „{ main-nav-crashes }”.
pages-crashes-new-startup = Gra nie uruchomiła się. Dlaczego i co zrobić — w sekcji „{ main-nav-crashes }”.

pages-crash-report = Gra crashowała{ $n ->
        [1] {""}
        [few] {" "}{ $n } razy
       *[many] {" "}{ $n } razy
    }

pages-crash-startup = Gra nie uruchomiła się{ $n ->
        [1] {""}
        [few] {" "}{ $n } razy
       *[many] {" "}{ $n } razy
    }

pages-crash-driver = Zepsuł się sterownik karty graficznej{ $n ->
        [1] {""}
        [few] {" "}{ $n } razy
       *[many] {" "}{ $n } razy
    }

pages-crash-memory-out = Komputerowi zabrakło pamięci{ $n ->
        [1] {""}
        [few] {" "}{ $n } razy
       *[many] {" "}{ $n } razy
    }

pages-crash-open-log = Otwórz dziennik

pages-crash-open-report = Otwórz raport

pages-crash-open-tip = Otworzy się w Notatniku

pages-crash-open-gz-tip = Pokażę plik w folderze: jest spakowany

pages-crash-where = Gdzie się zepsuło: { $kind ->
        [block] blok
        [mob] stworzenie
        [item] przedmiot
       *[picture] obrazek
    } „{ $name }”

pages-crash-suspects = Zamieszane mody

pages-crash-pack = paczka zasobów: zmienia to, na czym gra się zepsuła, i była wtedy włączona

pages-crash-pack-off-tip = Wyłączę paczkę w ustawieniach gry. Włączyć z powrotem można jednym przyciskiem.

pages-crash-calm = Po tym grano jeszcze { $n } { $n ->
        [one] raz
        [few] razy
       *[many] razy
    } i crash się nie powtórzył.

pages-crash-after = Crashe zaczęły się po zmianach zrobionych { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}i jeszcze { $rest }
    }. Jeśli przed nimi wszystko działało — przywróć jak było.

pages-crash-undo = Przywróć jak było

pages-crash-changed-since = Po tym crashu mody już zmieniano ({ $ago }). Wejdź do gry i sprawdź, czy się powtarza.

pages-crash-later = Po tym gra się uruchamiała, ale nie było jeszcze takiej gry, w której świat by się otworzył i spokojnie zamknął. Gdy tylko tak będzie — crash trafi do starych.

pages-crash-came-back = Ten crash już znikał, a potem wracał.

pages-crash-details = Szczegóły
pages-crash-hide = Ukryj na stronie głównej
pages-crash-show = Pokaż na stronie głównej
pages-crash-started = Od tego czasu gra już się uruchomiła.

pages-crash-shaders = Shadery w czasie crashów: { $list }

pages-crash-shaders-off = wyłączone

pages-crash-memory = Gra miała do { $memory } pamięci

pages-crash-mib = MB

pages-crash-times = Kiedy: { $list }

pages-changed-none = Od ostatniej gry bez crasha ({ $calm }) mody i paczki zasobów się nie zmieniały.

pages-changed-head = Co się zmieniło od ostatniej gry bez crasha ({ $calm })

pages-changed-pack-on = Włączono paczkę zasobów „{ $name }”

pages-changed-pack-off = Wyłączono paczkę zasobów „{ $name }”

pages-changed-added-mod = Dodano mod „{ $name }” { $version }

pages-changed-added-library = Dodano bibliotekę „{ $name }” { $version }

pages-changed-removed-mod = Schowano mod „{ $name }”

pages-changed-removed-library = Schowano bibliotekę „{ $name }”

pages-changed-version = „{ $name }”: była wersja { $then }, jest { $now }

pages-changed-suspect = on też jest zamieszany w crash

pages-changed-versions-tip = Możesz wrócić do dawnej wersji { $version }

pages-changed-more = i jeszcze { $n } { $n ->
        [one] zmiana
        [few] zmiany
       *[many] zmian
    }

pages-tip-memory = Ustaw { $gb } GB

pages-tip-memory-tip = Zmienię pamięć w twojej instalacji w launcherze. Można to cofnąć w oknie „{ history-title }”.

pages-tip-copy-path = Skopiuj ścieżkę

pages-tip-copied = Skopiowano

pages-tip-graphics = Ustawienia grafiki

pages-tip-graphics-tip = Otworzą się ustawienia grafiki Windows

pages-tip-versions-tip = Zainstaluj inną wersję tego moda

pages-tip-cleanup-tip = Ile miejsca co zajmuje, i usuwanie starych rzeczy

pages-why-named = wskazał go loader modów

pages-why-owner = { $kind ->
        [block] to jego blok
        [mob] to jego stworzenie
        [item] to jego przedmiot
        [picture] to jego obrazek
       *[other] to jego rzecz
    }

pages-why-code = jego kod działał w chwili błędu

pages-why-mixin = wbudował swój kod w grę tam, gdzie się zepsuła

pages-why-engine = przechodzą przez niego prawie wszystkie błędy — sam rzadko jest winny

pages-why-gone = teraz nie jest zainstalowany

pages-why-updated = od tamtej pory zaktualizowany: był { $then }, jest { $now }

pages-authors-looking = Sprawdzam, czy autorzy moda znają ten błąd…

pages-authors-search = Szukaj u autorów moda

pages-authors-search-tip = Poszukam podobnych zgłoszeń błędów na stronie moda na GitHub

pages-authors-error = Nie udało się poszukać u autorów: { $error }

pages-authors-none = Nie znaleziono podobnych zgłoszeń u autorów moda.

pages-authors-open = Otwórz stronę błędów moda

pages-authors-open-tip = Tam możesz powiedzieć autorom o crashu

pages-authors-known = Autorzy moda znają ten błąd

pages-authors-alike = Autorzy moda mają coś podobnego — możliwe, że to to samo

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] jeszcze nie naprawiono
        [fixed] oznaczono jako naprawiony: pomoże nowa wersja moda
       *[closed] zamknięto bez naprawy
    } · zaktualizowano { $when }

pages-settings-mod-tip = Ustawienia tego moda — te same, co w nim samym

pages-settings-shader-tip = Ustawienia tego shadera — te same, co w Iris

pages-one-shader = Wybierz jeden shader. Tylko jeden może działać naraz.

pages-fix-wait = Poprawki już czekają w kolejce lub wersje modów są przypięte.
