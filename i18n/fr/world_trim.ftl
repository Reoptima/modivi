# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Part avec l'élagage
world_trim-here-picked = Part : marqué à la main
world_trim-here-important = Part : marqué à la main, mais il y a quelque chose d'important ici
world_trim-here-pinned = Reste : épinglé à la main
world_trim-here-guarded = Reste : il y a quelque chose d'important à côté
world_trim-here-stays = { $n ->
        [0] Reste : rien n'est retiré selon le temps
       *[other] Reste : les joueurs y sont restés plus de { $n } min
    }
world_trim-here-recent = Reste : quelqu'un y est passé récemment
world_trim-here-played = Reste : à { $n } { $n ->
        [one] chunk
       *[other] chunks
    } au plus des endroits où l'on a joué
world_trim-here-finished = Reste : le jeu a fini cet endroit
world_trim-here-unreadable = Reste : impossible de le lire

## The ways to trim
world_trim-ways = Comment élaguer
world_trim-way-gentle = En douceur
    .text = Seulement les bords inachevés du monde, que le jeu a commencés puis laissés.
world_trim-way-usual = Normal
    .text = Là où les joueurs sont restés moins de { $minutes } min, à plus de { $margin } { $margin ->
        [one] chunk
       *[other] chunks
    } des endroits où ils ont joué. Ne touche pas { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } autour de ce qui est important.
world_trim-way-strong = Fort
    .text = Là où les joueurs sont restés moins de { $minutes } min. Ne touche pas { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } autour de ce qui est important.
world_trim-way-stronger = Très fort
    .text = Là où les joueurs sont restés moins de { $minutes } min. Ne touche pas { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } autour de ce qui est important.
world_trim-way-own = Personnalisé
    .text = Comme réglé dans « { world_trim-tune } ».
world_trim-tune = Régler
world_trim-tune-edges = Avec « { world_trim-way-gentle } », le temps et l'ancienneté ne comptent pas : seuls les bords inachevés partent.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Ce chunk reste, quoi que disent les règles
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Ce chunk part, même si les règles le gardent
world_trim-card-rules = Selon les règles
    .tip = Part ou reste, selon les règles plus haut

## Trimming
world_trim-title = Élaguer le terrain
    .text = Retire du monde les endroits où les joueurs ne sont presque pas allés, et le monde devient plus petit. Si quelqu'un y va plus tard, le jeu recrée ces endroits tels qu'ils étaient avant les joueurs.
world_trim-time = { $n ->
        [0] Ne rien retirer selon le temps
       *[other] Retirer là où les joueurs sont restés moins de { $n } min
    }
world_trim-radius = Ne pas toucher autour des joueurs, des lits, des repères et du précieux : { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ({ $blocks } blocs)
    .tip = Un chunk est un morceau du monde de 16 × 16 blocs. Les coffres et tonneaux ne protègent que leur propre chunk.
world_trim-margin = { $n ->
        [0] Pas de marge autour des endroits où l'on a joué
       *[other] Autour des endroits où l'on a joué, il reste { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
    }
    .tip = Les endroits où les joueurs ont passé au moins le temps ci-dessus. Le terrain autour se voit de là-bas, et le jeu et les mods le créent de toute façon autour du joueur. Les bords inachevés partent aussi ici.
world_trim-margin-from = { $who ->
        [mod] { $name } crée du terrain jusqu'à { $far } { $far ->
                [one] chunk
               *[other] chunks
            } autour du joueur.
        [lan] { $name } crée du terrain jusqu'à { $far } { $far ->
                [one] chunk
               *[other] chunks
            } autour du joueur quand le monde est ouvert avec « Ouvrir au LAN » ou tourne sur un serveur.
       *[game] Le jeu crée du terrain jusqu'à { $far } { $far ->
                [one] chunk
               *[other] chunks
            } autour du joueur : c'est son réglage « Distance d'affichage ».
    }
world_trim-opened = Garder les coffres ouverts
    .tip = Des endroits où quelqu'un a seulement ouvert un coffre avant de partir. Décoché, ils peuvent partir aussi : il y aura de nouveau des coffres fermés.
world_trim-age = { $n ->
        [0] Peu importe quand quelqu'un est venu la dernière fois
        [7] Et là où personne n'est venu depuis une semaine
        [30] Et là où personne n'est venu depuis un mois
        [90] Et là où personne n'est venu depuis trois mois
        [180] Et là où personne n'est venu depuis six mois
        [365] Et là où personne n'est venu depuis un an
       *[other] Et là où personne n'est venu depuis { $n } jours
    }
    .tip = Les endroits où quelqu'un est venu récemment restent, même s'il y a passé peu de temps.
world_trim-all = Dans toutes les dimensions
    .tip = { world_trim-ask-all }
world_trim-hand = Marquer à la main
    .text = Choisis « { world_trim-tool-keep } » ou « { world_trim-tool-cut } » et passe la souris sur la carte. Ou clique sur un chunk et décide dans sa fiche.
world_trim-tool-look = Regarder
world_trim-tool-keep = Garder
world_trim-tool-cut = Retirer
world_trim-tool-erase = Effacer les marques
world_trim-brush = Pinceau :
world_trim-brush-frame = Cadre
    .tip = Trace un cadre ou clique sur deux coins. Au clavier, appuie sur Entrée à chaque coin. Les flèches déplacent le centre d'un chunk. Échap annule le premier coin.
world_trim-hand-count = Épinglés : { $keep }, retirés à la main : { $cut }
world_trim-hand-clear = Effacer toutes les marques
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Annuler
    .tip = Annuler : { $step }
    .none = Rien à annuler.
world_trim-redo = Rétablir
    .tip = Rétablir : { $step }
    .none = Rien à rétablir.
    .keys = { $redo } ou { $also }
world_trim-undone = Annulé : { $step }
world_trim-redone = Rétabli : { $step }
world_trim-undo-trimmed = L'élagage est déjà écrit dans le monde : on l'annule dans « { history-title } ».
# A step; $n: the chunks it changed.
world_trim-step-keep = « { world_trim-tool-keep } » sur { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-cut = « { world_trim-tool-cut } » sur { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-erase = « { world_trim-tool-erase } » sur { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-rules = « { world_trim-card-rules } » sur { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-clear = « { world_trim-hand-clear } »
world_trim-step-spare = « { world_trim-spare } » sur { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = « { $way } »
world_trim-step-tune = un changement dans « { world_trim-tune } »
world_trim-key-stays = Reste
world_trim-key-goes = Part
world_trim-key-guarded = Reste : quelque chose d'important à côté
world_trim-key-pinned = Épinglé à la main
world_trim-key-picked = Retiré à la main
world_trim-key-important = Retiré à la main, mais il y a quelque chose d'important
world_trim-plan-chunks = { $n } { $n ->
        [one] chunk part
       *[other] chunks partent
    } sur { $all }
world_trim-plan-size = Le terrain du monde sera plus petit de { $size }
world_trim-plan-backup = Les anciens fichiers vont d'abord dans la sauvegarde, pour pouvoir annuler l'élagage.
world_trim-plan-unreadable = Chunks qui n'ont pas pu être lus : { $n }. On n'y touche pas.
world_trim-warn = { $n ->
        [one] Un endroit marqué à la main contient quelque chose d'important
       *[other] Des endroits marqués à la main contiennent quelque chose d'important
    }
world_trim-warn-time = Les joueurs y sont restés jusqu'à { $time }
world_trim-warn-mark = À côté : { $what }
world_trim-warn-near = Quelque chose de précieux à côté
world_trim-warn-finds = Il y a : { $what }
world_trim-spare = Ne pas retirer l'important
    .tip = Enlever la marque « { world_trim-tool-cut } » des endroits où il y a quelque chose d'important. Ils resteront.
world_trim-show = Montrer
    .tip = Montrer ces endroits sur la carte
world_trim-spared = { $n ->
        [one] { $n } chunk avec quelque chose d'important reste
       *[other] { $n } chunks avec quelque chose d'important restent
    }
world_trim-shown = Endroits avec quelque chose d'important : { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-trimming = Élagage : { $done } sur { $all }
world_trim-go = Élaguer…
    .reading = Le monde doit d'abord être lu jusqu'au bout
    .none = Rien à retirer : bouge le curseur ou marque des endroits à la main
    .game = Ferme d'abord le jeu
    .elsewhere = Ce monde est dans le dossier d'un autre jeu. Choisis ce jeu dans Modivi, et tu pourras l'élaguer
world_trim-game-open = Le jeu est ouvert : ferme-le et réessaie.
world_trim-done = { $n } { $n ->
        [one] chunk retiré
       *[other] chunks retirés
    }, le terrain du monde est plus petit de { $size }
world_trim-skipped = Fichiers laissés tels quels : { $n }.
world_trim-stopped = Le jeu est ouvert. L'élagage s'est arrêté. Les fichiers restants sont intacts.

## The question before trimming
world_trim-ask = Élaguer « { $name } » ?
world_trim-ask-what = Dans « { $place } », { $n } { $n ->
        [one] chunk part
       *[other] chunks partent
    }. Le terrain du monde sera plus petit de { $size }.
world_trim-ask-all = L'élagage concerne toutes les dimensions. Les chunks protégés restent dans toutes les dimensions. Les suppressions manuelles ne concernent que celle-ci.
world_trim-ask-again = Quand quelqu'un reviendra à ces endroits, le jeu les recréera tels qu'ils étaient avant les joueurs : sans constructions ni traces.
world_trim-ask-backup = Les anciens fichiers vont dans la sauvegarde. L'espace disque est libéré quand tu supprimes cette sauvegarde dans « { history-title } » ou dans « { space-title } ».
world_trim-ask-undo = Tu peux annuler dans « { history-title } ». De préférence avant de rejouer dans ce monde : l'annulation remet ces parties du monde entières, telles qu'elles sont maintenant.
world_trim-ask-go = Élaguer
world_trim-ask-wait = Attends quelques secondes et regarde encore une fois ce qui part

world_trim-close = Arrêter l'élagage et fermer Modivi après cette région ? Tu peux annuler les changements dans « { history-title } ».
world_trim-discard = Fermer et perdre les marques d'élagage manuelles de toutes les dimensions ?
world_trim-finishing = Fin de l'enregistrement de la région…
world_trim-cancelled = Élagage arrêté. Les régions restantes sont intactes.
world_trim-busy = Attends la fin des changements en attente.
