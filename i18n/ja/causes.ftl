# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Mod「{ $mod }」がありません{ $version ->
        [none] {""}
       *[other] {" "}（バージョン { $version }）
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = これを必要とするMod：{ $names }。{ $search ->
        [failed] {" "}Modrinthでは見つかりませんでした。名前で探してください。
        [unfit] {" "}Modrinthには、このゲームに合うバージョンがありません。
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = 「{ $mod }」{ $version } をダウンロード
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = 「{ $mod }」の別のバージョンが必要なModがあります
# Under it. $names: those mods.
causes-version-needed = 必要とするMod：{ $names }。
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n }個のModが別のゲームバージョン用です（今は { $have }）
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n }個のModが { $wants } 用ですが、このゲームは { $have } です
causes-packs = 起動時に{ $n }個のリソースパックがゲームによって無効になります。別のバージョン用だからです
# On a server's folder.
causes-client = クライアント用のModが{ $n }個あります。サーバーには不要で、起動の妨げになることがあります
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names }[ほか{ $n }個](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = { $n }個のModを外す
causes-off = { $n }個のModをオフにする
# Beside the resource packs the game will switch off.
causes-keep = オンのままにする
