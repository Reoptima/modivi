# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = The mod “{ $mod }” is missing{ $version ->
        [none] {""}
       *[other] {" "}(version { $version })
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Mods that need it: { $names }.{ $search ->
        [failed] {" "}I couldn’t find it on Modrinth, so search for it by name.
        [unfit] {" "}Modrinth has no version that fits your game.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Download “{ $mod }” { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Some mods need a different version of “{ $mod }”
# Under it. $names: those mods.
causes-version-needed = Mods that need it: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } { $n ->
        [one] mod is
       *[other] mods are
    } made for a different game version, and you have { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } { $n ->
        [one] mod is
       *[other] mods are
    } made for { $wants }, and this game has { $have }
causes-packs = The game will turn off { $n } resource { $n ->
        [one] pack
       *[other] packs
    } when it starts: they are for a different version
# On a server's folder.
causes-client = { $n } client-side { $n ->
        [one] mod
       *[other] mods
    }: a server has no use for them, and they may keep it from starting
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [and { $n } more](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Remove { $n } { $n ->
        [one] mod
       *[other] mods
    }
causes-off = Turn off { $n } { $n ->
        [one] mod
       *[other] mods
    }
# Beside the resource packs the game will switch off.
causes-keep = Keep them on
