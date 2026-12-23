

windows-undo = Annuler

windows-tick-all = Tout cocher

windows-untick-all = Tout décocher

windows-toast-done = Terminé

windows-toast-done-n = Terminé : { $n } { $n ->
        [one] changement
       *[other] changements
    }

windows-toast-failed = { $line } (changements en tout : { $n })

windows-toast-cancel = Rétablir

windows-toast-undo-tip = Remettre comme avant : les fichiers t'attendent dans la sauvegarde

windows-toast-hide = Masquer

windows-undo-title = Remettre comme avant ?

windows-undo-toast-note = Ce qui est apparu après ce changement ne sera pas supprimé – cela ira dans la sauvegarde.

windows-news = Ce qui est nouveau :
windows-news-of = Nouveautés : { $name }
windows-news-fold = Nouveautés

windows-careful = Attention

windows-peek-waiting = Je vérifie si quelque chose va casser après la mise à jour…

windows-peek-failed = Je n'ai pas pu vérifier ce qui allait casser : { $error }

windows-peek-fine = Vérifié : d'après ce qu'écrivent les mods eux-mêmes, rien ne va casser après la mise à jour.

windows-peek-breaks = C'est écrit dans les nouvelles versions elles-mêmes : avec ce que tu as installé, le jeu ne se lancera pas.

windows-peek-after = Après la mise à jour : { $problem }

windows-peek-update-too = Mettre aussi à jour « { $name } »

windows-peek-hold = Ne pas encore mettre à jour « { $name } »
    .tip = Je décoche. Tu le mettras à jour plus tard, quand les bonnes versions des autres mods seront sorties

windows-peek-unread = Toutes les nouvelles versions n'ont pas pu être lues : { $errors }

windows-kept = Je laisse tel quel ({ $n })

windows-close-launcher = Avant, ferme le jeu et le launcher Minecraft.

windows-close-game = Le jeu est ouvert en ce moment : tout sera mis en place quand tu le fermeras. Si quelque chose se passe mal, tu peux tout annuler dans « { history-title } ».
windows-back-anytime = Si quelque chose se passe mal, tu peux tout annuler dans « { history-title } ».
windows-close-server = Avant, arrête le serveur. Si quelque chose se passe mal, tu peux tout annuler dans « { history-title } » de ce serveur.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [one] Installer un mod qui ne vient pas de Modrinth ?
   *[other] Installer des mods qui ne viennent pas de Modrinth ?
}
    .ok = Installer
    .wait = Attends quelques secondes et lis ce qui est écrit ici
    .text = Un mod est un programme : dans le jeu, il peut faire sur l'ordinateur tout ce que fait n'importe quel programme. { $n ->
        [one] Ce fichier ne vient pas de Modrinth, et Modivi n'a rien pour le vérifier :
       *[other] Ces fichiers ne viennent pas de Modrinth, et Modivi n'a rien pour les vérifier :
    }
    .trust = { $n ->
        [one] Ne l'installe
       *[other] Ne les installe
    } que si tu fais confiance à la personne dont { $n ->
        [one] il vient.
       *[other] ils viennent.
    }
    .antivirus = Avant l'installation, l'antivirus vérifiera chaque fichier.
    .antivirus-off = L'antivirus est éteint ou il n'y en a pas, il ne peut donc pas vérifier les fichiers.
    .antivirus-none = Sur cet ordinateur, Modivi ne peut pas vérifier les fichiers avec un antivirus.

windows-danger = { $n ->
    [one] L'antivirus a trouvé un mod dangereux
   *[other] L'antivirus a trouvé des mods dangereux
}
    .text = { $n ->
        [one] L'antivirus a vérifié un mod qui ne vient pas de Modrinth et y a trouvé une menace. Modivi ne l'a pas installé :
       *[other] L'antivirus a vérifié des mods qui ne viennent pas de Modrinth et y a trouvé une menace. Modivi ne les a pas installés :
    }
    .advice = Mieux vaut ne plus prendre de fichiers à la personne dont { $n ->
        [one] il vient, et ne pas ouvrir ce fichier toi-même.
       *[other] ils viennent, et ne pas ouvrir ces fichiers toi-même.
    }
    .ok = Compris

windows-viewer-count = { $n } sur { $all }

windows-viewer-next = Suivant
windows-toast-in = { $what } (dans « { $game } »)

windows-way-own = Comme configuration à part
    .tip = Son propre dossier : ses propres mods, réglages et mondes. Ton jeu ne change pas.
windows-way-add = Ajouter à mes mods
    .tip = Les mods du pack s'ajoutent aux tiens dans « { $game } ». Tes mods restent.
windows-way-advice = conseillé
windows-way-name = Nom
windows-way-folder = Dossier
windows-way-other-folder = Autre dossier…
windows-way-mine = Reprendre mes réglages de jeu : touches, langue, son et liste des serveurs
windows-way-will = Ce qui va se passer
windows-way-will-install = Le launcher Minecraft aura une configuration « { $name } » avec son propre dossier de jeu.
windows-way-will-plain = Le launcher télécharge le jeu lui-même au premier lancement.
windows-way-will-loader = Modivi y installe { $loader } { $version } pour Minecraft { $mc }. Le launcher télécharge le jeu lui-même au premier lancement.
windows-way-will-files = { $n ->
    [one] { $n } fichier du pack va
   *[other] { $n } fichiers du pack vont
} dans le dossier.
windows-way-will-remove = Tu peux retirer toute cette configuration dans « { games-title } » : rien n'est supprimé, le dossier part dans les sauvegardes.
windows-way-line = •  { $line }
windows-way-what = À prendre : { $n } sur { $total }
windows-way-launcher = Ferme le launcher Minecraft s'il est ouvert : il réécrit sa liste de configurations.
windows-way-ok = Créer la configuration
windows-toast-show = Afficher
windows-way-where = Où jouer
windows-way-official = { games-official }
windows-way-will-modrinth = La Modrinth App n'a pas encore installé ce jeu chez toi : c'est donc elle qui ouvre le pack, installe le jeu et en fait tout de suite une configuration.
windows-way-will-theirs = { $launcher } télécharge les mods et le jeu lui-même. La nouvelle installation apparaît dans « { games-title } » quand tu reviens dans Modivi ; on la retire dans { $launcher } même.
windows-way-open = Ouvrir dans { $launcher }
windows-way-opened = { $launcher } s'ouvre avec le pack
windows-way-not-opened = Impossible d'ouvrir { $launcher }
windows-way-will-install-in = { $launcher } aura une configuration « { $name } ».
windows-way-will-their-loader = { $launcher } télécharge { $loader } { $version } pour Minecraft { $mc } et le jeu lui-même au premier lancement.
windows-way-will-their-plain = { $launcher } télécharge le jeu lui-même au premier lancement.
windows-way-will-remove-in = Tu peux retirer cette configuration dans { $launcher } même.
windows-way-close = Ferme { $launcher } s'il est ouvert : Modivi écrit la nouvelle configuration dans sa liste.
windows-way-will-their-ready = { $launcher } a déjà Minecraft { $mc } avec { $loader } { $version } : la configuration est tout de suite prête à jouer.

windows-way-archive = Le lanceur ouvrira toute l’archive, y compris les mods hors Modrinth. Modivi ne les analysera pas avec un antivirus. N’ouvre que les packs de confiance.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Sortie { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Sortie { $ago }](term-fresh), mais « { $name } » en a besoin
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Toutes ces mises à jour ont moins d'un jour, aucune n'est donc cochée. Tu peux attendre demain ou cocher ce qu'il te faut.
       *[no] { $n } { $n ->
            [one] mise à jour a moins d'un jour, elle n'est donc pas cochée. Si tu en as besoin maintenant, coche-la.
           *[other] mises à jour ont moins d'un jour, elles ne sont donc pas cochées. Si tu en as besoin maintenant, coche-les.
        }
    }
