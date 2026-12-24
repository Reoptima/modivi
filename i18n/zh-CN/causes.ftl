# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = 缺少模组“{ $mod }”{ $version ->
        [none] {""}
       *[other] {" "}（版本 { $version }）
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = 需要它的模组：{ $names }。{ $search ->
        [failed] {" "}在 Modrinth 上没有找到它，请按名称搜索。
        [unfit] {" "}Modrinth 上没有适合你游戏的版本。
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = 下载“{ $mod }”{ $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = 有些模组需要另一个版本的“{ $mod }”
# Under it. $names: those mods.
causes-version-needed = 需要它的模组：{ $names }。
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } 个模组是为其他游戏版本制作的，而你的是 { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } 个模组是为 { $wants } 制作的，而这个游戏用的是 { $have }
causes-packs = 游戏启动时会关闭 { $n } 个资源包：它们适用于其他版本
# On a server's folder.
causes-client = { $n } 个客户端模组：服务器用不到它们，而且可能导致服务器无法启动
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [等另外 { $n } 个](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = 移除 { $n } 个模组
causes-off = 关闭 { $n } 个模组
# Beside the resource packs the game will switch off.
causes-keep = 保持开启
