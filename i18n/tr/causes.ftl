# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = “{ $mod }” modu eksik{ $version ->
        [none] {""}
       *[other] {" "}(sürüm { $version })
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Ona ihtiyaç duyan modlar: { $names }.{ $search ->
        [failed] {" "}Modrinth’te bulamadım, adıyla ara.
        [unfit] {" "}Modrinth’te oyununa uyan bir sürüm yok.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = “{ $mod }” { $version } indir
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Bazı modlara “{ $mod }” için başka bir sürüm gerekiyor
# Under it. $names: those mods.
causes-version-needed = Ona ihtiyaç duyan modlar: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } mod başka bir oyun sürümü için yapılmış, sende ise { $have } var
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } mod { $wants } için yapılmış, bu oyunda ise { $have } var
causes-packs = Oyun başlarken { $n } kaynak paketini kapatacak: başka bir sürüm içinler
# On a server's folder.
causes-client = { $n } istemci modu: sunucuda gereksizler ve açılmasını engelleyebilirler
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [ve { $n } tane daha](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = { $n } modu kaldır
causes-off = { $n } modu kapat
# Beside the resource packs the game will switch off.
causes-keep = Açık bırak
