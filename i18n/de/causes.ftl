# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Es fehlt der Mod „{ $mod }“{ $version ->
        [none] {""}
       *[other] {" "}in Version { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Diese Mods brauchen ihn: { $names }.{ $search ->
        [failed] {" "}Auf Modrinth habe ich ihn nicht gefunden – such nach dem Namen.
        [unfit] {" "}Auf Modrinth gibt es keine Version, die zu deinem Spiel passt.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = „{ $mod }“ { $version } herunterladen
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Einige Mods brauchen eine andere Version von „{ $mod }“
# Under it. $names: those mods.
causes-version-needed = Diese Mods brauchen sie: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } Mods sind für eine andere Spielversion gemacht, du hast { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } Mods sind für { $wants } gemacht, dieses Spiel hat { $have }
causes-packs = { $n } Ressourcenpakete schaltet das Spiel beim Start aus: Sie sind für eine andere Version
# On a server's folder.
causes-client = { $n } Client-Mods: Auf dem Server sind sie überflüssig und können den Start verhindern
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [und { $n } weitere](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = { $n } Mods entfernen
causes-off = { $n } Mods ausschalten
# Beside the resource packs the game will switch off.
causes-keep = Eingeschaltet lassen
