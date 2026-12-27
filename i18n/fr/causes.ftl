# Texts of src/game/causes.rs: problems with one cause, told as one card.
# A card for several mods that lack the same one. $mod: that one; $version: the version its button brings, "none" where any will do.
causes-missing = Il manque le mod « { $mod } »{ $version ->
        [none] {""}
       *[other] {" "}en version { $version }
    }
# Under it. $names: the mods that need it. $search: "failed" when Modrinth was asked and did not find it, "unfit" when it has no version
# for this game, else "none".
causes-needed = Ces mods en ont besoin : { $names }.{ $search ->
        [failed] {" "}Je ne l'ai pas trouvé sur Modrinth : cherche-le par son nom.
        [unfit] {" "}Modrinth n'a aucune version qui convienne à ton jeu.
       *[none] {""}
    }
# Its button, where another mod needs another version. $mod: the mod; $version: the version it downloads.
causes-download = Télécharger « { $mod } » { $version }
# A card for several mods that need another version of the same mod, or of the loader ($mod).
causes-version = Des mods ont besoin d'une autre version de « { $mod } »
# Under it. $names: those mods.
causes-version-needed = Ces mods en ont besoin : { $names }.
# The titles of cards about several files; their names are under the title. $n: how many, two or more.
# $have: the version of the game here.
causes-game = { $n } mods sont faits pour une autre version du jeu, et tu as la { $have }
# $wants: the loader they are made for; $have: the one here.
causes-loader = { $n } mods sont faits pour { $wants }, et ce jeu a { $have }
causes-packs = Le jeu désactivera { $n } packs de ressources au démarrage : ils sont pour une autre version
# On a server's folder.
causes-client = { $n } mods côté client : le serveur n'en a pas besoin et ils peuvent l'empêcher de démarrer
# Many names: the first few ($names) and how many more ($n). Hovering the marked words shows all the names: keep the mark as it is.
causes-more = { $names } [et { $n } de plus](pages-rest)
# The buttons of such cards. They open a question where each file has a tick. $n: how many, two or more.
causes-remove = Retirer { $n } mods
causes-off = Désactiver { $n } mods
# Beside the resource packs the game will switch off.
causes-keep = Les laisser activés
