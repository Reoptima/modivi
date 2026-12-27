# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Не вистачає мода «{ $mod }»{ $version ->
        [none] {""}
       *[other] {" "}версії { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Він потрібен модам: { $names }.{ $search ->
        [failed] {" "}Знайти його на Modrinth не вдалося — пошукай за назвою.
        [unfit] {" "}Відповідної версії для твоєї гри на Modrinth немає.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Завантажити «{ $mod }» { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Модам потрібна інша версія «{ $mod }»
# Under it. $names: those mods.
causes-version-needed = Вона потрібна модам: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } { $n ->
        [one] мод зроблено
        [few] моди зроблено
       *[many] модів зроблено
    } для іншої версії гри, а в тебе { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } { $n ->
        [one] мод зроблено
        [few] моди зроблено
       *[many] модів зроблено
    } для { $wants }, а в цій грі { $have }
causes-packs = { $n } { $n ->
        [one] пакет ресурсів
        [few] пакети ресурсів
       *[many] пакетів ресурсів
    } гра вимкне під час запуску: вони для іншої версії
# On a server's folder.
causes-client = { $n } { $n ->
        [one] клієнтський мод
        [few] клієнтські моди
       *[many] клієнтських модів
    }: на сервері вони зайві й можуть завадити йому запуститися
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [і ще { $n }](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Прибрати { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }
causes-off = Вимкнути { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }
# Beside the resource packs the game will switch off.
causes-keep = Залишити ввімкненими
