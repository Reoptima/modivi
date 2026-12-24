# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Falta el mod «{ $mod }»{ $version ->
        [none] {""}
       *[other] {" "}en la versión { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Lo necesitan estos mods: { $names }.{ $search ->
        [failed] {" "}No lo encontré en Modrinth; búscalo por su nombre.
        [unfit] {" "}En Modrinth no hay ninguna versión que sirva para tu juego.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Descargar «{ $mod }» { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Varios mods necesitan otra versión de «{ $mod }»
# Under it. $names: those mods.
causes-version-needed = La necesitan estos mods: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } mods son para otra versión del juego, y tú tienes la { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } mods son para { $wants }, y este juego tiene { $have }
causes-packs = El juego desactivará { $n } paquetes de recursos al iniciarse: son para otra versión
# On a server's folder.
causes-client = { $n } mods de cliente: en el servidor sobran y pueden impedir que arranque
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [y { $n } más](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Quitar { $n } mods
causes-off = Desactivar { $n } mods
# Beside the resource packs the game will switch off.
causes-keep = Dejarlos activados
