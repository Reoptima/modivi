main-logo-tip = Modivi – du latin modus vivendi, « façon de vivre ensemble » : pour que les mods s'entendent bien entre eux

main-help-tip = Comment utiliser le programme : une courte visite

main-lang-tip = Langue

main-tagline = mods et mondes Minecraft en ordre

main-game = Jeu
    .none = Introuvable
    .tip = La configuration dont Modivi vérifie les mods. En général, celle avec laquelle tu as joué en dernier.
    .tip-others = Quelle configuration vérifier : du launcher Minecraft ou d'un autre launcher.

main-game-instance = { $name } ({ $launcher })

main-play = Jouer
    .open = Jeu ouvert

main-play-running = Le jeu est déjà ouvert

main-play-lost = J'ouvre { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] le launcher Minecraft
    }. Mais n'entre pas dans { $place } pour l'instant : on y a joué avec « { $name } », et il n'est plus là – tout ce qui vient de lui y disparaîtra. Pour réparer ça, va sur la page « Mon jeu ».

main-play-errors = J'ouvre { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] le launcher Minecraft
    }. Mais d'abord, répare { $n } { $n ->
        [one] erreur
       *[other] erreurs
    } sur la page « Mon jeu » : à cause { $n ->
        [one] d'elle
       *[other] d'elles
    }, le jeu risque de ne pas démarrer.

main-play-ready = { $launcher ->
        [prism] J'ouvre Prism Launcher – lance là-bas l'instance « { $game } »
        [modrinth] J'ouvre Modrinth App – lance là-bas l'instance « { $game } »
        [curseforge] J'ouvre CurseForge App – lance là-bas l'instance « { $game } »
        [atlauncher] J'ouvre ATLauncher – lance là-bas l'instance « { $game } »
       *[official] J'ouvre le launcher Minecraft – clique là-bas sur « Jouer »
    }

main-launcher-opening = J'ouvre { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] le launcher Minecraft
    }…

main-launcher-failed = { $launcher ->
        [prism] Ça n'a pas marché : Prism Launcher ne s'est pas ouvert
        [modrinth] Ça n'a pas marché : Modrinth App ne s'est pas ouverte
        [curseforge] Ça n'a pas marché : CurseForge App ne s'est pas ouverte
        [atlauncher] Ça n'a pas marché : ATLauncher ne s'est pas ouvert
       *[official] Ça n'a pas marché : le launcher Minecraft ne s'est pas ouvert
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Le launcher Minecraft
    } est introuvable sur cet ordinateur. Ouvre-le toi-même.

main-refresh = Revérifier
    .tip = Regarder de nouveau les fichiers et les mises à jour

main-checked = { $n ->
        [0] Rien à vérifier pour l'instant
        [one] { $n } fichier vérifié en { $whole },{ $tenths } s
       *[other] { $n } fichiers vérifiés en { $whole },{ $tenths } s
    }

main-offline = Pas de connexion à Modrinth – les mises à jour n'ont pas été vérifiées
main-offline-down = Modrinth ne fonctionne pas en ce moment – les mises à jour n'ont pas été vérifiées
main-offline-closed = Modrinth n'accepte pas ce réseau – les mises à jour n'ont pas été vérifiées
main-offline-busy = Modrinth demande d'attendre une minute – les mises à jour n'ont pas été vérifiées
main-offline-old = Modrinth ne répond plus à cette version de Modivi – mets Modivi à jour
main-offline-clock = L'horloge de l'ordinateur semble fausse – les mises à jour n'ont pas été vérifiées
main-offline-swapped = Quelque chose intercepte la connexion à Modrinth (antivirus, réseau de l'école ou du travail) – les mises à jour n'ont pas été vérifiées
main-offline-remembered = Les mods sont affichés tels que Modrinth les connaissait { $ago }.

main-nav-home = Mon jeu

main-nav-build = Mes mods

main-nav-catalog = Découvrir

main-nav-crashes = Plantages

main-nav-more = Plus

main-running = Le jeu est ouvert en ce moment
    .text = Tu peux installer et mettre à jour : tout sera mis en place quand tu fermeras le jeu.

main-loading = Je regarde ce que tu as d'installé…

main-loader = Passer { $loader } à { $version } ?
    .ok = Mettre à jour
    .note = Je fais comme le programme d'installation de { $name } : j'ajoute la nouvelle version et j'y fais passer ta configuration du launcher. Tes mods restent où ils sont.
    .note-own = Je remplace dans le fichier de cette version uniquement les parties de { $name } ; le reste ne change pas. Toutes les configurations qui lancent cette version auront le nouveau chargeur. Tes mods restent où ils sont.

main-memory = Donner { $gb } Go de mémoire au jeu ?
    .ok = Donner
    .note = Je change dans ta configuration du launcher Minecraft seulement la mémoire (dans « [Arguments JVM](term-jvm-args) », le nombre après -Xmx). Le reste ne bouge pas.

main-close-launcher = Ferme avant le launcher Minecraft, sinon il risque d'écraser ses réglages. Tu peux tout annuler dans « { history-title } ».

main-update-files = { $kind ->
        [mods] Mettre à jour { $n } { $n ->
            [one] mod
           *[other] mods
        } ?
        [packs] Mettre à jour { $n } { $n ->
            [one] pack de ressources
           *[other] packs de ressources
        } ?
        [shaders] Mettre à jour { $n } { $n ->
            [one] shader
           *[other] shaders
        } ?
        [datapacks] Mettre à jour { $n } { $n ->
            [one] pack de données
           *[other] packs de données
        } ?
       *[files] Mettre à jour { $n } { $n ->
            [one] fichier
           *[other] fichiers
        } ?
    }
    .ok = Mettre à jour
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Avant le remplacement, Modivi vérifiera le fichier téléchargé et les mods actifs. En cas de nouveau conflit ou de vérification incomplète, ton mod restera tel quel.
main-back-files = { $n ->
        [1] Revenir à l'ancienne version ?
       *[other] Revenir aux anciennes versions de { $n } fichiers ?
    }
    .ok = Revenir

main-remove-files = Retirer { $n } { $n ->
        [one] fichier
       *[other] fichiers
    } ?
    .ok = Retirer

main-remove-some = Retirer la sélection ({ $n }) ?

main-off-files = Désactiver { $n } { $n ->
        [one] fichier
       *[other] fichiers
    } ?
    .ok = Désactiver quand même

main-needed-by = Ces mods dépendent de « { $name } » : { $users }. Sans lui, ils ne marcheront plus.

main-worlds-risk = On a joué avec « { $name } » dans { $place }. Si tu y entres sans lui, tout ce qui vient de lui (constructions, objets, créatures) disparaîtra pour toujours. Tant que tu n'y entres pas, rien n'est perdu : tu peux récupérer le mod.

main-update-line = { $name } : de { $from } à { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = Faire { $n } { $n ->
        [one] changement
       *[other] changements
    } ?
    .ok = Faire les changements
main-group-off = Modivi ne peut pas les réparer seul : tu peux les désactiver
main-changes-left = { $n ->
        [one] Il reste { $n } problème sans bouton : dans « { main-nav-home } », le problème lui-même dit quoi faire.
       *[other] Il reste { $n } problèmes sans bouton : dans « { main-nav-home } », chacun dit quoi faire.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Retirer « { $name } » ({ $file })
main-change-off = Désactiver « { $name } »
main-change-on = Activer « { $name } »
# $to: the new version (may end with a mark like " (bêta)").
main-change-update = Mettre à jour « { $name } » vers { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Modifier le fichier de réglages { $file }
main-change-other = Une autre correction

main-switch-stopped = Je n'ai pas touché aux mods : le launcher est resté sur l'ancienne version du jeu

main-failed-error = Ça n'a pas marché : { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = mods { $mods }, bibliothèques { $libraries }, packs de ressources { $packs }, shaders { $shaders }, packs de données { $datapacks }, sur Modrinth { $known }

main-check-offline = Modrinth est inaccessible : { $error }

main-check-error = ERREUR

main-check-warning = ALERTE

main-check-info = INFO

main-check-update = MAJ

main-check-crash = PLANTAGE

main-check-page = Page du mod : { $url }
main-check-site = Site de { $loader } : { $url }

main-check-not-in-all = n'est pas dans « Tout mettre à jour »

main-check-came-back = avait déjà disparu puis est revenu

main-check-quiet = ne s'est pas répété : parties calmes depuis : { $n }

main-check-suspects = suspects : { $names }

main-check-changed = changé depuis la partie { $game } : { $list }

main-check-unchanged = changé depuis la partie { $game } : rien

main-check-button = bouton

main-task-install = Installer { $name }
main-task-installs = Installer { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-updates = Mettre à jour { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-undo = Remettre comme avant
main-task-changes = { $n } { $n ->
    [one] changement
   *[other] changements
}
main-why-version = C'était pour la version { $was } du jeu, mais c'est maintenant la { $now } qui est installée. Regarde la liste des mods : les mises à jour pour la nouvelle version y seront.

main-play-after = J'installe d'abord ce qui est dans la file, puis j'ouvre le launcher moi-même.
main-play-after-set = Le jeu s'ouvrira tout seul quand tout sera installé. Clique encore et je ne l'ouvrirai pas.
main-game-named = Configuration : { $game }
main-why-needed = « { $name } » est maintenant nécessaire à : { $users }. Si tu veux quand même le retirer, clique encore sur « Retirer » dans la liste des mods.

main-task-new-install = Créer la configuration « { $name } »

main-why-copies-before = Le monde n'a pas été copié avant, je n'ai donc rien changé ensuite.
main-why-undo-before = Le changement d'avant n'a pas été annulé complètement, alors je ne touche pas au reste : sinon, les fichiers se mélangeraient. Pas annulés : { $n } { $n ->
        [one] changement
       *[other] changements
    }. Tu peux les annuler de nouveau dans « { history-title } ».

main-task-key = Changer une touche

main-task-distance = Changer les distances d'affichage et de simulation

main-task-move = Passage à Minecraft { $mc }
main-task-copy-world = Copie du monde « { $name } »
main-task-world-back = Monde « { $name } » depuis la copie
main-worlds-stopped = Je n'ai pas restauré les mondes à partir de leurs copies : il faut d'abord que tout le reste revienne
