scan-profile-plain = { $mc } – sans mods

scan-profile = { $mc } – { $loader } { $version }

scan-loader-none = jeu sans mods

scan-file-not-pack = ce n'est pas un pack

scan-file-broken = le fichier est abîmé
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Impossible de lire { $file }. Relance la vérification dans un instant.
scan-unread-short = Fichier illisible pour le moment

scan-file-not-resourcepack = ce n'est pas un pack de ressources (peut-être une archive qui contient des packs)

scan-file-not-shader = ce n'est pas un shader

scan-file-not-datapack = ce n'est pas un pack de données
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = c'est un plugin pour les serveurs Paper et Spigot, pas un mod

scan-folder-mods = mods

scan-folder-packs = packs de ressources

scan-folder-shaders = shaders

scan-folder-datapacks = packs de données
scan-folder-plugins = plugins

scan-folder-world = packs de données du monde « { $world } »

scan-fix-remove = Retirer

scan-fix-remove-old = Retirer l'ancienne

scan-fix-remove-name = Retirer « { $name } »

scan-fix-update = Mettre à jour « { $name } »

scan-fix-loader = Passer { $loader } à { $version }

scan-fix-download = Télécharger « { $name } »

scan-fix-replace = Remplacer par { $version }

scan-library-off = Tes mods ont besoin de « { $name } ». Ce mod est désactivé.
scan-library-choice = Impossible de choisir un mod pour « { $mod } ». Vérifie les mods désactivés dans la liste.
scan-enable-changed = Impossible d'activer le mod. Vérifie à nouveau le jeu et les fichiers.
scan-fix-enable = Activer « { $name } »
scan-fix-off = Désactiver « { $name } »
scan-fix-keep-on = Le laisser activé

scan-fix-config-back = Remettre comme avant

scan-fix-config-reset = Réinitialiser les réglages

scan-loader-new = Une nouvelle version de { $loader } est sortie : { $version } (tu as { $have }). Ce n'est pas obligatoire, mais certains nouveaux mods en ont besoin.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Une nouvelle version de { $loader } est sortie : { $version } (tu as { $have }). Cette version du jeu semble avoir été réglée à la main. Modivi n'y touche pas, pour ne pas perdre ce qui y a été ajouté : l'installateur du site en met une nouvelle à côté, sans ces ajouts. Ce n'est pas obligatoire, mais certains nouveaux mods en ont besoin.

scan-loader-new-other = Une nouvelle version de { $loader } est sortie : { $version } (tu as { $have }). C'est { $launcher } qui l'installe : tu peux la mettre à jour dans les réglages de l'instance. Ce n'est pas obligatoire, mais certains nouveaux mods en ont besoin.
scan-loader-new-server = Une nouvelle version de { $loader } est sortie : { $version } (le serveur a { $have }). Tu peux la mettre à jour avec le même installateur que celui qui a servi à monter le serveur. Ce n'est pas obligatoire, mais certains nouveaux mods en ont besoin.

scan-stray = Dans le dossier « { $folder } », il y a « { $file } » – le jeu ne voit pas ce genre de fichier. Il est sûrement de trop.
scan-nested = Le dossier « { $folder } » dans « { $mods } » contient { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } – le jeu ne charge pas les mods des dossiers placés dans « { $mods } ».

scan-config-broken = Les réglages de « { $name } » sont cassés (fichier « { $file } », ligne { $line }). À cause de ça, le jeu risque de ne pas démarrer.

scan-config-broken-file = Le fichier de réglages « { $file } » est cassé (ligne { $line }). À cause de ça, le jeu risque de ne pas démarrer.

scan-twice = « { $name } » est installé deux fois. Le jeu ne prend qu'une copie – mieux vaut retirer l'ancienne.

scan-not-a-mod = « { $file } » ne ressemble pas à un mod – le jeu ne le chargera pas.

scan-not-a-mod-why = « { $file } » ne ressemble pas à un mod – le jeu ne le chargera pas ({ $why }).

scan-wrong-loader = « { $name } » est fait pour { $wants }. Il ne fonctionnera pas avec { $have } dans la version choisie.
# Multiple loaders and no reliable last launch.
scan-choose-game = Choisis une version du jeu en haut de la fenêtre pour vérifier tes mods. Modivi ne sait pas à quelle version tu as joué en dernier.

scan-server-only = « { $name } » ne sert que sur les serveurs – dans le jeu normal, il ne fait rien.
scan-client-only = « { $name } » est un mod côté client : sur un serveur, il est de trop et peut l'empêcher de démarrer.
scan-client-skipped = « { $name } » est un mod côté client : le serveur ne le charge pas. Il ne gêne pas, mais il est de trop ici : tu peux l'enlever.

scan-dep-missing = « { $name } » a besoin d'un autre mod – « { $mod } »{ $count ->
        [0] {""}
       *[other] {" "}(version { $rule })
    }, mais il n'est pas là.{ $search ->
        [failed] {" "}Je n'ai pas réussi à le trouver sur Modrinth – cherche-le par son nom.
        [unfit] {" "}Il n'y a pas de version pour ton jeu sur Modrinth.
       *[other] {""}
    }

scan-wrong-game = « { $name } » est fait pour une autre version du jeu (il faut { $rule }, tu as { $have }).

scan-dep-version = « { $name } » a besoin d'une autre version de « { $dep } » : il faut { $rule }, et tu as { $have }.{ $installer ->
        [yes] {" "}Mets { $dep } à jour avec son programme d'installation.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = « { $name } » ne fonctionne qu'avec une autre version de « { $mod } » : il lui faut { $rule }, alors que les autres mods acceptent { $other }. Avec eux, il ne démarrera pas.
scan-dep-optional = « { $name } » ne fonctionne pas avec toutes les versions de « { $dep } » : il accepte { $rule }, et tu as { $have }. Avec les deux ensemble, le jeu ne démarrera pas.

scan-rule-or = {" "}ou{" "}

scan-breaks = « { $name } » et « { $other } » ne marchent pas ensemble – c'est ce qu'écrit l'auteur. Garde-en seulement un.

scan-conflicts = « { $name } » et « { $other } » risquent de mal marcher ensemble – c'est ce qu'écrit l'auteur.

scan-incompatible = « { $name } » et « { $other } » ne marchent pas ensemble (c'est indiqué sur Modrinth). Garde-en seulement un.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] « { $name } » { $version } utilise des parties de « { $other } » que la version { $new } n’a pas.
   *[0] « { $name } » { $version } utilise des parties de « { $other } » que la version { $new } n’a pas, et risque de mal fonctionner.
}

scan-unused-library = « { $name } » est une bibliothèque pour d'autres mods, mais pour l'instant personne n'en a besoin. Tu peux la retirer.

scan-bad-file = Dans le dossier « { $folder } », il y a « { $file } » : { $problem }.

scan-datapack-format = Le pack de données « { $name } » du monde « { $world } » est fait pour une autre version du jeu – il risque de ne pas marcher (format { $lo }–{ $hi }, il faut { $want }).

scan-pack-format = { $state ->
        [on] Pour le jeu, le pack de ressources « { $name } » est fait pour une autre version, et il le désactivera au lancement. Tu peux le laisser activé, mais certaines images risquent d'être fausses
       *[off] Le pack de ressources « { $name } » est fait pour une autre version du jeu – certaines images risquent d'être fausses
    }{ $told ->
        [no] {""}
       *[yes] {" "}(format { $lo }–{ $hi }, il faut { $want })
    }.

scan-pack-missing = Le pack de ressources « { $name } » est activé dans le jeu, mais son fichier est introuvable. Au lancement, le jeu le retirera lui-même de la liste.

scan-project-gone = Le mod « { $name } » a complètement disparu de Modrinth, alors qu'il y était avant. Cela arrive quand on trouve un virus dans un mod – ou quand l'auteur l'a simplement supprimé. Mieux vaut le retirer tant que tu ne sais pas pourquoi.

scan-version-gone = Ta version du mod « { $name } » a été retirée de Modrinth. En général, on retire ainsi de vieilles versions, mais parfois des versions avec des virus. Mieux vaut en installer une autre.

scan-unknown-origin = Je ne sais pas d'où vient le mod « { $name } » : Modrinth n'a pas ce fichier. Tu l'as téléchargé toi-même – sur CurseForge, GitHub ou le site de l'auteur ? Alors tout va bien. Si tu ne te rappelles pas d'où il vient, mieux vaut le retirer.

scan-world-lacking = Dans { $place }, on a joué avec le mod « { $name } », mais { $state ->
        [off] il est désactivé en ce moment
       *[missing] il n'est pas là en ce moment
    }. Si tu y entres sans lui, tout ce qui vient de lui disparaîtra pour toujours.

scan-overlap = « { $pack } » remplace { $n } { $n ->
        [one] image
       *[other] images
    } de « { $other } ». C'est normal – c'est comme ça que marchent les packs.

scan-keep-fits = cette version convient aussi à la nouvelle

scan-keep-likely = il se lancera sûrement tel quel

scan-keep-unknown = il n'est pas sur Modrinth – regarde sur le site de l'auteur
