common-quote = « { $text } »

common-list-sep = {", "}

common-close = Fermer

common-cancel = Annuler

common-back = Retour

common-stop = Arrêter
common-pause = Pause

common-beta = Bêta
    .text = Cette section est nouvelle : elle fonctionne, mais elle change encore et peut contenir des erreurs.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Ordre
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = En savoir plus

common-memory-unknown = Je n'ai pas pu savoir combien de mémoire a l'ordinateur.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] « Installer le client » (« Install client »)
       *[other] « Install client »
    }
common-install-server = { $loader ->
        [NeoForge] « Installer le serveur » (« Install server »)
       *[other] « Install server »
    }

common-group-off = Tu les as, mais ils sont désactivés – les activer

common-close-game-first = Ferme d'abord le jeu : il réécrit lui-même ses réglages en se fermant.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Comme sur l'ordinateur
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group } : { $choice }
common-ver-update = de { $from } à { $to }

common-bulk-all = Tout sélectionner

common-bulk-picked = Sélectionnés : { $n }

common-bulk-clear = Désélectionner

# Undo or delete a backup that is no longer there.
common-backup-missing = Cette sauvegarde est indisponible. Elle a peut-être été supprimée ou la modification a déjà été annulée.

# Gallery and mod screenshots.
common-picture = Image { $n } sur { $total }

# Shared action on two pages.
common-delete-forever = Supprimer pour de bon

# Shared action on two pages.
common-check-again = Vérifier à nouveau
