# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Не хватает мода «{ $mod }»{ $version ->
        [none] {""}
       *[other] {" "}версии { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Он нужен модам: { $names }.{ $search ->
        [failed] {" "}Найти его на Modrinth не получилось — поищи по названию.
        [unfit] {" "}Подходящей версии для твоей игры на Modrinth нет.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Скачать «{ $mod }» { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Модам нужна другая версия «{ $mod }»
# Under it. $names: those mods.
causes-version-needed = Она нужна модам: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } { $n ->
        [one] мод сделан
        [few] мода сделаны
       *[many] модов сделаны
    } для другой версии игры, а у тебя { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } { $n ->
        [one] мод сделан
        [few] мода сделаны
       *[many] модов сделаны
    } для { $wants }, а в этой игре { $have }
causes-packs = { $n } { $n ->
        [one] ресурспак
        [few] ресурспака
       *[many] ресурспаков
    } игра выключит при запуске: они для другой версии
# On a server's folder.
causes-client = { $n } { $n ->
        [one] клиентский мод
        [few] клиентских мода
       *[many] клиентских модов
    }: на сервере они лишние и могут помешать ему запуститься
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [и ещё { $n }](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Убрать { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }
causes-off = Выключить { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }
# Beside the resource packs the game will switch off.
causes-keep = Оставить включёнными
