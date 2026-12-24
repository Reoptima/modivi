# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Falta o mod “{ $mod }”{ $version ->
        [none] {""}
       *[other] {" "}na versão { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Mods que precisam dele: { $names }.{ $search ->
        [failed] {" "}Não consegui encontrá-lo no Modrinth; procure pelo nome.
        [unfit] {" "}O Modrinth não tem uma versão que sirva para o seu jogo.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Baixar “{ $mod }” { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Alguns mods precisam de outra versão de “{ $mod }”
# Under it. $names: those mods.
causes-version-needed = Mods que precisam dela: { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } mods são feitos para outra versão do jogo, e a sua é a { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } mods são feitos para { $wants }, e este jogo tem { $have }
causes-packs = O jogo vai desativar { $n } pacotes de recursos ao iniciar: eles são para outra versão
# On a server's folder.
causes-client = { $n } mods de cliente: no servidor eles sobram e podem impedir que ele inicie
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [e mais { $n }](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Remover { $n } mods
causes-off = Desativar { $n } mods
# Beside the resource packs the game will switch off.
causes-keep = Deixar ativados
