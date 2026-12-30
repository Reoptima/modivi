scan-profile-plain = { $mc } — bez modów

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = gra bez modów

scan-file-not-pack = to nie paczka

scan-file-broken = plik jest uszkodzony
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Nie udało się odczytać { $file }. Sprawdź ponownie za chwilę.
scan-unread-short = Na razie nie udało się odczytać pliku

scan-file-not-resourcepack = to nie paczka zasobów (może to archiwum, w którym leżą paczki)

scan-file-not-shader = to nie shader

scan-file-not-datapack = to nie paczka danych
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = to plugin do serwerów Paper i Spigot, a nie mod

scan-folder-mods = mody

scan-folder-packs = paczki zasobów

scan-folder-shaders = shadery

scan-folder-datapacks = paczki danych
scan-folder-plugins = pluginy

scan-folder-world = paczki danych świata „{ $world }”

scan-fix-remove = Schowaj

scan-fix-remove-old = Schowaj starą

scan-fix-remove-name = Schowaj „{ $name }”

scan-fix-update = Zaktualizuj „{ $name }”

scan-fix-loader = Zaktualizuj { $loader } do { $version }

scan-fix-download = Pobierz „{ $name }”

scan-fix-replace = Zamień na { $version }

scan-library-off = Twoje mody wymagają moda „{ $name }”. Jest teraz wyłączony.
scan-library-choice = Nie udało się wybrać moda dla „{ $mod }”. Sprawdź wyłączone mody na liście.
scan-enable-changed = Nie udało się włączyć moda. Sprawdź ponownie grę i pliki.
scan-fix-enable = Włącz „{ $name }”
scan-fix-off = Wyłącz „{ $name }”
scan-fix-keep-on = Zostaw włączoną

scan-fix-config-back = Przywróć jak było

scan-fix-config-reset = Resetuj ustawienia

scan-loader-new = Wyszła nowa wersja { $loader }: { $version } (masz { $have }). Nie trzeba aktualizować, ale niektóre nowe mody jej wymagają.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Wyszła nowa wersja { $loader }: { $version } (masz { $have }). Wygląda na to, że tę wersję gry ustawiano ręcznie. Modivi jej nie zmienia, żeby nie przepadło to, co do niej dodano: instalator ze strony doda obok nową, już bez tych dodatków. Nie trzeba aktualizować, ale niektóre nowe mody jej wymagają.

scan-loader-new-other = Wyszła nowa wersja { $loader }: { $version } (masz { $have }). Instaluje ją program { $launcher }: aktualizować można w ustawieniach instancji. Nie trzeba aktualizować, ale niektóre nowe mody jej wymagają.
scan-loader-new-server = Wyszła nowa wersja { $loader }: { $version } (serwer ma { $have }). Można ją zaktualizować tym samym instalatorem, którym zrobiono serwer. Nie trzeba aktualizować, ale niektóre nowe mody jej wymagają.

scan-stray = W folderze „{ $folder }” leży „{ $file }” — gra nie widzi takich plików. Pewnie jest tam niepotrzebny.
scan-nested = W folderze „{ $folder }” w „{ $mods }” { $n ->
        [one] leży { $n } mod
        [few] leżą { $n } mody
       *[many] leży { $n } modów
    } — gra nie wczytuje modów z folderów w „{ $mods }”.

scan-config-broken = Ustawienia „{ $name }” są zepsute (plik „{ $file }”, wiersz { $line }). Przez to gra może się nie uruchomić.

scan-config-broken-file = Plik ustawień „{ $file }” jest zepsuty (wiersz { $line }). Przez to gra może się nie uruchomić.

scan-twice = „{ $name }” jest zainstalowany dwa razy. Gra użyje tylko jednej kopii — starą lepiej schować.

scan-not-a-mod = „{ $file }” nie wygląda na mod — gra go nie wczyta.

scan-not-a-mod-why = „{ $file }” nie wygląda na mod — gra go nie wczyta ({ $why }).

scan-wrong-loader = „{ $name }” jest zrobiony do { $wants }. Nie zadziała z { $have } w wybranej wersji gry.
# Multiple loaders and no reliable last launch.
scan-choose-game = Wybierz wersję gry u góry okna, aby sprawdzić mody. Modivi nie wie, która wersja była ostatnio uruchamiana.

scan-server-only = „{ $name }” jest potrzebny tylko na serwerach — w zwykłej grze nic nie robi.
scan-client-only = „{ $name }” to mod tylko dla klienta. Na serwerze jest zbędny i może nie pozwolić serwerowi ruszyć.
scan-client-skipped = „{ $name }” to mod tylko dla klienta: serwer go nie wczytuje. Nie przeszkadza, ale tutaj jest zbędny, można go usunąć.

scan-dep-missing = Do „{ $name }” potrzebny jest jeszcze jeden mod — „{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}(wersje { $rule })
    }, ale go nie ma.{ $search ->
        [failed] {" "}Nie udało się go znaleźć na Modrinth — poszukaj po nazwie.
        [unfit] {" "}Na Modrinth nie ma wersji do twojej gry.
       *[other] {""}
    }

scan-wrong-game = „{ $name }” jest zrobiony dla innej wersji gry (potrzebna { $rule }, a ty masz { $have }).

scan-dep-version = Do „{ $name }” potrzebna jest inna wersja „{ $dep }”: potrzebna { $rule }, a jest { $have }.{ $installer ->
        [yes] {" "}Zaktualizuj { $dep } przez jego instalator.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = „{ $name }” działa tylko z inną wersją moda „{ $mod }”: potrzebuje { $rule }, a pozostałym modom pasuje { $other }. Razem z nimi się nie uruchomi.
scan-dep-optional = „{ $name }” nie działa z każdą wersją „{ $dep }”: pasuje { $rule }, a jest { $have }. Z obydwoma naraz gra się nie uruchomi.

scan-rule-or = {" "}lub{" "}

scan-breaks = „{ $name }” i „{ $other }” nie działają razem — tak pisze autor. Zostaw tylko jeden.

scan-conflicts = „{ $name }” i „{ $other }” mogą źle działać razem — tak pisze autor.

scan-incompatible = „{ $name }” i „{ $other }” nie działają razem (tak jest napisane na Modrinth). Zostaw tylko jeden.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] „{ $name }” { $version } używa części „{ $other }”, których nie ma w wersji { $new }.
   *[0] „{ $name }” { $version } używa części „{ $other }”, których nie ma w wersji { $new }, i może działać z błędami.
}

scan-unused-library = „{ $name }” to biblioteka dla innych modów, ale teraz nikt jej nie potrzebuje. Można ją schować.

scan-bad-file = W folderze „{ $folder }” leży „{ $file }”: { $problem }.

scan-datapack-format = Paczka danych „{ $name }” w świecie „{ $world }” jest zrobiona dla innej wersji gry — może nie działać (format { $lo }–{ $hi }, potrzebny { $want }).

scan-pack-format = { $state ->
        [on] Gra uważa, że paczka zasobów „{ $name }” jest dla innej wersji, więc wyłączy ją przy uruchomieniu. Możesz zostawić ją włączoną, ale część obrazków może wyglądać źle
       *[off] Paczka zasobów „{ $name }” jest zrobiona dla innej wersji gry — część obrazków może wyglądać źle
    }{ $told ->
        [no] {""}
       *[yes] {" "}(format { $lo }–{ $hi }, potrzebny { $want })
    }.

scan-pack-missing = Paczka zasobów „{ $name }” jest włączona w grze, ale jej pliku nie ma. Przy uruchomieniu gra sama usunie ją z listy.

scan-project-gone = Mod „{ $name }” zniknął z Modrinth całkowicie, choć wcześniej tam był. Tak bywa, gdy w modzie znajdą wirusa — albo autor po prostu go usunął. Lepiej go schowaj, dopóki nie dowiesz się, o co chodzi.

scan-version-gone = Twoją wersję moda „{ $name }” usunięto z Modrinth. Zwykle usuwa się tak stare wersje, ale czasem wersje z wirusami. Lepiej zainstaluj inną.

scan-unknown-origin = Nie wiem, skąd jest mod „{ $name }”: na Modrinth nie ma takiego pliku. Pochodzi z CurseForge, GitHub lub ze strony autora? Wtedy wszystko w porządku. Jeśli nie wiesz, skąd jest — lepiej go schowaj.

scan-world-lacking = W { $place } grano z modem „{ $name }”, a { $state ->
        [off] teraz jest wyłączony
       *[missing] teraz go nie ma
    }. Jeśli wejdziesz tam bez niego, wszystko, co z niego tam jest, zniknie na zawsze.

scan-overlap = „{ $pack }” zastępuje { $n } { $n ->
        [one] obrazek
        [few] obrazki
       *[many] obrazków
    } z „{ $other }”. To normalne — tak działają paczki.

scan-keep-fits = ta wersja pasuje też do nowej

scan-keep-likely = pewnie uruchomi się i tak

scan-keep-unknown = nie ma go na Modrinth — sprawdź na stronie autora
