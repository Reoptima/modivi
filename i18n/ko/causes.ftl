# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = 모드 “{ $mod }”이(가) 없습니다{ $version ->
        [none] {""}
       *[other] {" "}(버전 { $version })
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = 필요로 하는 모드: { $names }.{ $search ->
        [failed] {" "}Modrinth에서 찾지 못했습니다. 이름으로 검색해 보세요.
        [unfit] {" "}Modrinth에 이 게임에 맞는 버전이 없습니다.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = “{ $mod }” { $version } 다운로드
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = “{ $mod }”의 다른 버전이 필요한 모드가 있습니다
# Under it. $names: those mods.
causes-version-needed = 필요로 하는 모드: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = 모드 { $n }개가 다른 게임 버전용입니다(지금은 { $have })
# $wants: the loader they are made for; $have: the one here.
causes-loader = 모드 { $n }개가 { $wants }용인데, 이 게임에는 { $have }이(가) 있습니다
causes-packs = 게임이 시작될 때 리소스 팩 { $n }개를 끕니다. 다른 버전용이기 때문입니다
# On a server's folder.
causes-client = 클라이언트 모드 { $n }개: 서버에는 필요 없고, 서버 실행을 막을 수 있습니다
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [외 { $n }개](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = 모드 { $n }개 빼기
causes-off = 모드 { $n }개 끄기
# Beside the resource packs the game will switch off.
causes-keep = 켜 둔 채로 두기
