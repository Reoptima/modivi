history-title = Ce que Modivi a changé
history-hint = Chaque changement peut être annulé : les anciens fichiers attendent dans des copies.
history-reading = Je lis ce qui a changé…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Il n'y a pas encore de changements à annuler ici.

history-total = Les copies prennent { $size }

history-free = Libérer de la place…
    .tip = Ouvre « Espace disque » : là, tu peux supprimer d'un coup toutes les copies de plus d'un mois
history-folder = Ouvrir le dossier des copies


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = fichiers en commun avec l'entrée du { $when } – ils ne prennent de la place qu'une fois

history-what-exactly = Quoi exactement : { $n } { $n ->
        [one] fichier
       *[other] fichiers
    }
history-old = ancienne entrée : les fichiers retirés reviendront, les nouvelles versions resteront – ce qui est en trop, la page « Mon jeu » te le dira ensuite
history-ai = Fait par l'IA
history-undo = Remettre comme avant

history-delete-tip = Supprimer la copie pour de bon. Ce changement ne pourra plus être annulé.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo } : { $what }
history-delete-name = Supprimer la copie pour de bon : { $what }


history-step-on = activé : { $file }
history-step-off = désactivé : { $file }
history-step-replaced = remplacé : { $file }

history-step-swapped = { $old }, remplacé par { $new }
history-step-removed = retiré : { $file }
history-step-added = ajouté : { $file }



history-files = { $act ->
        [updated] Mis à jour
        [added] Installé
        [removed] Retiré
        [off] Désactivé
        [on] Activé
       *[changed] Modifié
    } : { $what }

history-trim = Élagage du monde « { $world } »

history-settings = Réglages des mods modifiés : { $n } { $n ->
        [one] fichier
       *[other] fichiers
    }
history-options = Options du jeu modifiées
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Modifié : { $what }
history-launcher = Configuration du jeu dans le launcher modifiée

history-world = { $act ->
        [added] Monde « { $name } » ajouté
        [removed] Monde « { $name } » retiré
       *[changed] Monde « { $name } » restauré à partir d'une copie
    }

history-mixed = { $n } { $n ->
        [one] fichier modifié
       *[other] fichiers modifiés
    } : { $parts }

history-undone = Remis comme avant : { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] pack de ressources
           *[other] packs de ressources
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] pack de données
           *[other] packs de données
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] pack de ressources
           *[other] packs de ressources
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] pack de données
           *[other] packs de données
        }
    } – { $names }

history-what-file = { $kind ->
        [mod] mod
        [pack] pack de ressources
        [shader] shader
        [plugin] plugin
       *[datapack] pack de données
    } « { $name } »

history-what-settings = réglages des mods : { $n } { $n ->
        [one] fichier
       *[other] fichiers
    }
history-what-options = options du jeu
history-what-launcher = configuration du jeu dans le launcher

history-what-world = monde « { $name } »

history-what-mixed = { $n } { $n ->
        [one] fichier
       *[other] fichiers
    } : { $parts }

history-part-mods = mods
history-part-packs = packs de ressources
history-part-shaders = shaders
history-part-datapacks = packs de données
history-part-plugins = plugins
history-part-worlds = mondes
history-part-settings = réglages des mods
history-part-options = options du jeu
history-part-launcher = launcher
history-part-other = autres fichiers



history-undo-what = { $what } – { $ago }
history-undo-note = Les fichiers apparus après ce changement ne seront pas supprimés : eux aussi iront dans une copie, et tu pourras l'annuler.



history-delete-ask = Supprimer la copie pour de bon – { $size } ?
    .text = Les mods, les mondes et les réglages eux-mêmes ne changeront pas. Mais ce changement ne pourra plus être annulé.
history-delete-shared = Supprimer la copie pour de bon – { $size } libérés ?
    .text = Une partie de ses fichiers est aussi dans l'entrée du { $when } : ils y restent, et cette entrée pourra toujours être annulée. Les mods, les mondes et les réglages eux-mêmes ne changeront pas, mais ce changement ne pourra plus être annulé.
history-delete-go = { common-delete-forever }

history-unfinished = pas terminé : Modivi a été fermé au milieu des changements. « { history-undo } » retire aussi ce qui était déjà installé.

history-bulk-hint = – coche-en plusieurs pour les remettre comme avant ou supprimer leurs copies d'un coup

history-bulk-undo = Remettre comme avant ({ $n })
    .tip = Remettre comme avant les changements cochés, un par un, du plus récent au plus ancien

history-bulk-delete = Supprimer les copies ({ $n })
    .tip = Supprimer pour de bon les copies des changements cochés. Ces changements ne pourront plus être annulés.

history-undo-many = Remettre comme avant { $n } { $n ->
        [one] changement
       *[other] changements
    } ?
    .note = Ils seront annulés un par un, du plus récent au plus ancien. Si l'un ne s'annule pas complètement, je ne toucherai pas aux autres, pour ne pas mélanger les fichiers. Les fichiers apparus après ces changements ne seront pas supprimés : eux aussi iront dans des copies.

history-undo-task = Remettre comme avant : { $what }

history-delete-many = Supprimer pour de bon les copies de { $n } { $n ->
        [one] changement
       *[other] changements
    } – { $size } libérés ?
    .text = Tes mods, tes mondes et tes réglages ne changent pas. Mais ces changements ne pourront plus être annulés.
    .shared = Certains de leurs fichiers sont aussi dans d'autres entrées : ils y restent, et ces entrées pourront toujours être annulées. Tes mods, tes mondes et tes réglages ne changent pas, mais ces changements ne pourront plus être annulés.

history-newer-change = Des fichiers ont encore changé depuis. Restaurer seulement l'ancienne copie peut laisser deux versions dans le jeu.

history-instance-limit = La configuration disparaîtra de Modrinth App. Une nouvelle annulation ne restaurera que les fichiers.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } de { $from } à { $to }
# The game's memory in GB, before and after.
history-said-memory = mémoire du jeu de { $from } à { $to } Go
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = réglages de { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = réglages de { $name } – { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = options du jeu – { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name } : { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Distance de simulation
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Versions précédentes rétablies : { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Pourquoi : { $why }
