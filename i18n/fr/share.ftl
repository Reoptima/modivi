share-pack-file = Modpack { $mc } { $time }

share-pack-name = Modpack { $mc }

share-pack-summary = Fait avec Modivi

share-server-folder = Mods pour le serveur { $mc } { $time }

share-server-readme = LIS-MOI

share-server-title = Mods pour le serveur Minecraft { $mc }

share-server-put = Mets tous les fichiers .jar de ce dossier dans le dossier mods du serveur.

share-server-loader = Le serveur a besoin de { $loader } { $version } pour Minecraft { $mc }.

share-server-no-loader = Le serveur a besoin de Minecraft { $mc }.

share-server-taken = Pris : { $n }.

share-server-left = Pas pris, car ils ne servent que dans le jeu lui-même, pas sur le serveur ({ $n }) :

share-server-unsure = Pris par précaution, car Modrinth ne sait rien d'eux ({ $n }) :

share-list-title = Mes mods pour Minecraft { $game }

share-list-mods = Mods ({ $n }) :

share-list-packs = Packs de ressources ({ $n }) :

share-list-shaders = Shaders ({ $n }) :


share-no-index = il n'y a pas de liste de mods dans le fichier – ce n'est pas un modpack Modrinth (.mrpack)

share-no-name = sans nom

share-other-game = Le modpack est fait pour Minecraft { $theirs }, mais tu as choisi la version { $mine }.

share-other-loader = Le modpack contient des mods pour { $theirs }, et toi tu as { $mine }.

share-offline = Pas de connexion à Modrinth : pour l'instant, il n'y a rien pour vérifier les fichiers, et je n'ai pas pu savoir quelles sont les versions des mods du modpack. Quand on ne sait pas laquelle est la plus récente, c'est toi qui décides.

share-lan-offline = Pas de connexion à Modrinth. Pour l'instant, je ne peux pas vérifier les fichiers de l'autre ordinateur. Vérifie la sélection.

share-strange = Un mod est un programme. Les mods non cochés ne viennent pas de Modrinth : Modrinth ne connaît pas ces fichiers, et il n'y a rien pour les vérifier. Coche-les si tu fais confiance à la personne qui te les a donnés.

share-strange-offline = Un mod est un programme. Pour l'instant, il n'y a rien pour vérifier les mods non cochés : pas de connexion à Modrinth. Coche-les si tu fais confiance à la personne qui te les a donnés.

share-have = Tu les as déjà, exactement les mêmes : { $n }.

share-foreign = Je saute les fichiers qui ne viennent pas de Modrinth : { $n }.

share-other-files = Je ne touche pas aux réglages et aux autres fichiers du modpack ({ $n }) – seulement aux mods, aux packs de ressources et aux shaders.

share-kept-newer = { $name } : tu as { $ours } – c'est plus récent que dans le modpack ({ $theirs })

share-update-line = { $name } : de { $ours } à { $theirs }

share-unsure-line = { $name } : tu as { $ours }, dans le modpack { $theirs }
share-ver-unsure = tu as { $ours }, le modpack a { $theirs }

share-group-get = Tu ne les as pas – les télécharger

share-group-take = Tu ne les as pas – les prendre dans le fichier du modpack

share-group-newer = Plus récents dans le modpack – mettre à jour

share-group-unsure = On ne sait pas lesquels sont plus récents – remplacer par la version du modpack ?

share-group-friend = Tu ne les as pas – les prendre par Wi-Fi

share-group-friend-unknown = Tu ne les as pas – les prendre par Wi-Fi (Modrinth ne connaît pas ces fichiers)

share-group-strange = Mods qui ne viennent pas de Modrinth – à installer si tu fais confiance à celui qui les envoie

share-picture-none = il n'y a pas de modpack Modivi dans cette image

share-picture-newer = cette image a été faite par une version plus récente de Modivi – mets le programme à jour

share-picture-gone = Je saute les fichiers qui ne sont plus sur Modrinth : { $n }.

share-group-world = Le monde – dans « Solo »

share-world-line = « { $world } » ({ $size })

share-world-line-renamed = « { $world } » ({ $size }). Tu as déjà un monde de ce nom, donc celui-ci s'appellera « { $name } ».

share-world-programs = Je saute { $n ->
    [one] { $n } programme
   *[other] { $n } programmes
} du monde « { $world } » : le monde n'en a pas besoin.

share-group-settings = Réglages du modpack
share-settings-line = Réglages des mods et du jeu du modpack : { $n } { $n ->
    [one] fichier
   *[other] fichiers
}
share-settings-put = Les réglages du modpack sont en place : { $n } { $n ->
    [one] fichier
   *[other] fichiers
}
