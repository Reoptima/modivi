## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Peuvent être mis à jour
# While it is not checked which of them go in.
updating-list = Mises à jour
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Nécessaires avec lui
       *[other] Nécessaires avec eux
    }
updating-held = Mise à jour impossible à cause d’un conflit
updating-stuck = Mise à jour impossible pour l’instant
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Sortie { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } à { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = avec : { $names }
updating-refuses = ne marche pas avec « { $name } » { $version }
updating-refused = « { $name } » { $version } ne marche pas avec cette version
updating-needs = a besoin de la nouvelle version de « { $name } »
updating-unread = Non vérifié : la nouvelle version n’a pas pu être lue
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Vérifié en partie : une partie du fichier n’a pas pu être lue à l’avance
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Vérifié en partie : il a besoin de « { $name } », qui n’a pas été lu en entier
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = nouveau mod, nécessaire pour : { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Installer { $name } { $version }
# On the right, where an update has its changes.
updating-new-about = Tu n’as pas encore ce mod. Les nouvelles versions d’autres mods en ont besoin : il s’installe donc avec elles.
# The title when not one can be updated.
updating-none = Mise à jour impossible pour l’instant
updating-checking = Je vérifie ce qui peut être mis à jour ensemble…
# $error: what went wrong.
updating-failed = Je n’ai pas pu vérifier ce qui peut être mis à jour : { $error }
updating-fine = Vérifié : d’après ce qu’écrivent les mods eux-mêmes, rien ne va casser après la mise à jour.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Si tu mets à jour tout ce qui est coché, le jeu ne se lancera pas : c’est écrit dans les mods eux-mêmes.
# $errors: what went wrong, several joined.
updating-not-read = Toutes les nouvelles versions n’ont pas pu être lues : { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Une fois les fichiers téléchargés, je les vérifierai en entier. Si je trouve un problème, je ne remplacerai rien et je te le dirai.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Il faut aussi : { $names }. Sans { $n ->
        [1] ce mod
       *[other] ces mods
    }, ta sélection ne peut pas être mise à jour, { $n ->
        [1] il est donc déjà coché
       *[other] ils sont donc déjà cochés
    }.
updating-said-on = Coché aussi : { $names }. « { $name } » ne peut être mis à jour qu’avec { $n ->
        [1] ce mod
       *[other] ces mods
    }.
updating-said-off = Décoché aussi : { $names }. Sans la nouvelle version de « { $name } », { $n ->
        [1] ce mod ne peut pas être mis
       *[other] ces mods ne peuvent pas être mis
    } à jour.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Coché aussi : { $names }. « { $name } » ne sert qu’avec cela.
updating-said-without = Sans « { $name } », impossible de mettre à jour : { $names }. C’est décoché aussi.
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Décoché aussi : { $names }. Sans le reste, cela ne sert pas.
# The card on the right. $n: how many updates.
updating-card = Mise à jour impossible à cause d’un conflit : { $n }
    .text = Les nouvelles versions de ces mods ne marchent pas avec ce que tu as installé. Si tu en mets à jour ne serait-ce qu’un, le jeu ne se lancera pas. Quand des versions sans conflit sortiront, je te reproposerai la mise à jour.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Conflit avec ce mod :
       *[other] Conflit avec ces mods :
    }
# Under such a mod. $n: how many updates.
updating-holds = bloque des mises à jour : { $n }
updating-blocker-needed = D’autres mods ont besoin de celui-ci, on ne peut donc pas le désactiver
updating-blocker-both = Ce mod n’est pas le seul à bloquer ces mises à jour
# The button beside it.
updating-off = Désactiver et mettre à jour { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = sera désactivé
updating-keep = Ne pas désactiver
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Mise à jour impossible pour l’instant : { $n }
# On the right until a mod is picked.
updating-pick = Clique sur un mod à gauche : ses nouveautés s’afficheront ici.
# At the bottom, beside the buttons.
updating-back = Tu peux tout annuler dans « { history-title } »
