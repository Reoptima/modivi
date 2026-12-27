queue-more = Détails
queue-go-on = Reprendre
    .tip = Je fais ce qui reste et je reprends les téléchargements commencés là où ils se sont arrêtés.
queue-pause-tip = J'arrête le travail : ce qui est téléchargé est gardé, et tu peux reprendre quand tu veux – ça repart là où ça s'est arrêté.
queue-line-reading = Je vérifie le jeu…
queue-line-pack = Je regarde ce qu'il y a dans le modpack…
queue-line-getting = Téléchargement de { $first } · { $mb }
queue-line-getting-two = Téléchargement de { $first } et { $second } · { $mb }
queue-line-getting-more = Téléchargement de { $first } et { $n } de plus · { $mb }
queue-line-mb = { $got } sur { $size }
queue-line-parts = par morceaux
    .tip = « { setup-parts } » est activé : ici, les téléchargements se bloquaient, alors les fichiers arrivent en petits morceaux. C'est plus lent, mais ça arrive. Tu peux le désactiver dans « { setup-title } ».
queue-line-doing = { $task }…
queue-line-checking = Je vérifie le résultat…
queue-line-pausing = Mise en pause…
queue-line-paused = En pause : { $task }
queue-line-paused-mb = En pause : { $task } · { $mb }
queue-line-game = Ferme le jeu et je termine : { $task }
queue-line-launcher = Ferme le launcher Minecraft et je termine : { $task }
queue-line-offline = Internet a été coupé. Je reprendrai tout seul quand il reviendra
queue-line-more = encore { $n } dans la file
queue-line-play = puis j'ouvrirai le jeu
queue-line-done = Terminé : { $task }
queue-line-failed = Échec : { $n } sur { $total }
queue-line-decide = { $n ->
    [1] Une tâche attend ta décision
   *[other] En attente de ta décision : { $n }
}
queue-title = Avancement
queue-decide = À décider
queue-now = En cours : { $task }
queue-now-paused = En pause : { $task }
queue-cancel-rest = Annuler le reste
    .tip = Ce qui est déjà installé reste ; je ne ferai pas le reste. Tu peux l'annuler dans « { history-title } ».
queue-next = Ensuite
queue-done = Terminé
queue-remove = Retirer de la file
queue-button-named = { $button } : « { $task } »
queue-parts = Télécharger par morceaux
queue-pace-finding = Je cherche la bonne taille de morceaux pour ce réseau.
queue-pace-small = Ce réseau coupe les longs téléchargements, donc les fichiers arrivent en petits morceaux. C'est plus lent, mais ils arrivent.
queue-pace-few = Le réseau ralentit quand beaucoup de morceaux arrivent en même temps, donc il en vient moins à la fois. C'est plus lent, mais ils arrivent.
queue-pace-usual = Le réseau fonctionne normalement : les morceaux sont gros, la vitesse est normale.
queue-undo = Restaurer
queue-space = Espace disque
queue-stopped = arrêté
queue-stopped-left = arrêté, { $n ->
        [one] il reste { $n } changement
       *[other] il reste { $n } changements
    }
queue-in-game = dans « { $game } »
queue-files-wait = et { $n } { $n ->
    [one] autre fichier en attente
   *[other] autres fichiers en attente
}
queue-steps = Fait : { $done } sur { $total }
queue-old-stay = Tant que les nouvelles versions ne sont pas arrivées, les anciennes restent : le jeu marche comme avant.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Installer quand même
    .tip = Les nouveaux fichiers seront mis en place malgré ce problème. Tout peut être annulé ensuite.
queue-hint = Tu peux installer d'autres choses : elles s'ajoutent à la file. Tout peut être annulé dans « { history-title } ».
queue-paused-hint = En pause, rien ne se perd : ce qui est téléchargé reste, et « { queue-go-on } » repart là où ça s'est arrêté. Tu peux jouer en attendant : les anciennes versions sont en place.
queue-in-queue = Dans la file
queue-getting-pct = Téléchargement, { $pct } %
queue-went = Terminé
queue-not-got = Échec
queue-close = Tout n'est pas encore installé
queue-close-state = Fait : { $done } sur { $total }{ $more ->
    [0] .
   *[other] , et encore { $more } dans la file.
}
queue-close-note = Si tu fermes maintenant, ce qui est fait reste. Modivi proposera d'installer le reste quand tu le rouvriras.
queue-close-beside = Le nouveau jeu n'est pas encore copié. Si tu fermes maintenant, il n'apparaîtra pas : il faudra l'installer à côté encore une fois plus tard. L'ancien jeu ne changera pas.
queue-close-new = La nouvelle configuration n'est pas encore dans le launcher. Si tu fermes maintenant, elle n'apparaîtra pas : il faudra réinstaller le modpack.
queue-close-wait = Attendre
queue-close-now = Fermer maintenant
queue-left = La dernière fois, tout n'a pas été installé
queue-left-note = { $n ->
    [one] Il reste { $n } changement
   *[other] Il reste { $n } changements
}. Tu peux installer le reste maintenant.
queue-left-go = Installer le reste
queue-left-no = Non merci
queue-left-unmade = La configuration « { $name } » n'existe pas encore : la dernière fois, Modivi a été fermé avant de la créer.
queue-left-make = Installer
queue-task-in = { $task } (pour « { $game } »)
queue-line-in = { $what } (pour « { $game } »)
queue-line-stopped = Arrêté : { $task }
queue-line-server = Arrête le serveur et je termine : { $task }

queue-journal-error = Les changements sont faits, mais le journal habituel n'a pas pu être enregistré. Vérifie la copie dans « { history-title } ».

queue-line-copying = Copie du monde « { $world } » · { $mb }
queue-line-copying-first = { $task } : copie de « { $world } » · { $mb }
queue-line-putting = Je restaure le monde « { $world } » · { $mb }
queue-copies-first = Je ne commencerai à changer le chargeur et les mods que quand toutes les copies seront prêtes et vérifiées.
queue-pause-copies = Les copies terminées sont gardées ; celle qui est en cours reprendra du début.
queue-copies-beside = L'ancien jeu ne change pas : je n'en prends que des copies.
queue-pause-beside = Ce qui est déjà copié n'est pas gardé : je recommencerai la copie du début.
