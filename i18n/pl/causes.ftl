# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Brakuje moda „{ $mod }”{ $version ->
        [none] {""}
       *[other] {" "}w wersji { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Potrzebują go mody: { $names }.{ $search ->
        [failed] {" "}Nie udało się go znaleźć na Modrinth – poszukaj po nazwie.
        [unfit] {" "}Na Modrinth nie ma wersji pasującej do twojej gry.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Pobierz „{ $mod }” { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Mody potrzebują innej wersji „{ $mod }”
# Under it. $names: those mods.
causes-version-needed = Potrzebują jej mody: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } { $n ->
        [one] mod jest zrobiony
        [few] mody są zrobione
       *[many] modów jest zrobionych
    } dla innej wersji gry, a masz { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } { $n ->
        [one] mod jest zrobiony
        [few] mody są zrobione
       *[many] modów jest zrobionych
    } dla { $wants }, a w tej grze jest { $have }
causes-packs = { $n } { $n ->
        [one] paczkę
        [few] paczki
       *[many] paczek
    } zasobów gra wyłączy przy starcie: są dla innej wersji
# On a server's folder.
causes-client = { $n } { $n ->
        [one] mod kliencki
        [few] mody klienckie
       *[many] modów klienckich
    }: na serwerze są zbędne i mogą przeszkodzić mu w uruchomieniu
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [i jeszcze { $n }](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Usuń { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }
causes-off = Wyłącz { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }
# Beside the resource packs the game will switch off.
causes-keep = Zostaw włączone
