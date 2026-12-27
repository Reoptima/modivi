pages-remove = Retirer

pages-switch-on = Activer
    .tip = Le réactiver. Le fichier n'est allé nulle part : il va simplement refonctionner.

pages-switch-off = Désactiver
    .tip = Le désactiver sans supprimer le fichier. Pour le remettre, utilise le même interrupteur.

pages-other-versions = Autres versions

pages-update = Mettre à jour{ $tag }

pages-new-version-tip = Nouvelle version : { $version }

pages-try-off-tip = Je le désactive sans le supprimer. Si le plantage disparaît, c'était lui. Un bouton permet de le réactiver.

pages-pill-off = désactivé

pages-pill-gone = retiré de Modrinth

pages-pill-unknown = pas de Modrinth

pages-opens-in-browser = S'ouvre dans le navigateur

pages-tab-mods = Mods

pages-tab-mods-about = Les mods ajoutent du nouveau au jeu. Clique sur un mod pour ouvrir sa page avec les images et la description.

pages-tab-libraries = Bibliothèques

pages-tab-libraries-about = Bibliothèques : elles n'ajoutent rien toutes seules, mais sans elles d'autres mods ne marchent pas.

pages-tab-packs = Packs de ressources

pages-tab-packs-about = Ils changent les images et les sons. Ceux qui sont activés dans le jeu en ce moment ont l'interrupteur vert à droite.

pages-tab-shaders = Shaders

pages-tab-shaders-about = Ils font de beaux éclairages et de belles ombres (il faut le mod Iris). Un seul peut être activé.

pages-tab-datapacks = Packs de données

pages-tab-datapacks-about = Ils vivent dans les mondes – chaque monde a les siens. On les active dans le jeu lui-même (quand on crée un monde ou avec la commande /datapack).

pages-tab-crashes-about = J'analyse les rapports de plantage : ce qui s'est cassé, quels mods sont concernés et ce que tu peux essayer. Les plantages identiques sont regroupés.

pages-tab-upgrade = Nouvelle version du jeu

pages-tab-upgrade-about = Tu veux mettre Minecraft à jour ? Vérifie à l'avance quels mods sont déjà sortis pour la nouvelle version – et quand tu es prêt, passe-y en un clic.

pages-state-errors = Le jeu risque de ne pas démarrer

pages-state-errors-text = J'ai trouvé { $n } { $n ->
        [one] problème
       *[other] problèmes
    }. { $how ->
        [all] { $n ->
            [1] Il a à droite un bouton qui le répare.
           *[other] Chacun a à droite un bouton qui le répare.
        }
        [off] Chacun a un bouton à droite. Ce que Modivi ne peut pas réparer seul, le bouton le désactive : le mod reste en place et tu peux le réactiver.
       *[some] Là où il y a un bouton à droite, il répare le problème. Pour les autres, le problème lui-même dit quoi faire.
    }

pages-state-crashed = Le jeu a planté récemment

pages-state-crashed-text = Va voir dans « Plantages » : tu y trouveras ce qui s'est cassé, qui est concerné et ce que tu peux essayer.

pages-state-warns = Il y a des choses à arranger

pages-state-warns-text = { $how ->
        [some] Le jeu va sûrement démarrer, mais il vaut mieux arranger certaines choses.
       *[other] Le jeu va sûrement démarrer, mais il vaut mieux arranger certaines choses : chaque problème ci-dessous a un bouton.
    }
pages-off-tip = Modivi ne peut pas réparer ça tout seul. Le mod est désactivé et son fichier reste en place : tu peux le réactiver avec son interrupteur dans « { main-nav-build } ».
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Jeu introuvable
pages-state-missing-text = Choisis une version de Minecraft dans le launcher et démarre-la au moins une fois.
pages-state-ok = Tout est prêt pour jouer

pages-state-ok-text = Le jeu devrait démarrer sans mauvaise surprise.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = C'est le Minecraft normal qui démarrera : les mods restent dans leur dossier et ne marcheront pas.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Aucun fichier abîmé. Modivi ne sait pas ce qui manque aux mods pour Minecraft 1.12 et avant : les mods eux-mêmes ne l'indiquent pas toujours.

pages-home-play = Jouer

pages-home-play-anyway = Jouer quand même

pages-home-fix-all = Tout réparer
    .tip = J'appliquerai les correctifs disponibles, sauf pour les mods épinglés et les changements déjà en attente.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Réparer

pages-home-crash-look = Voir le plantage

pages-home-todo = À faire

pages-home-crash = Le jeu a planté le { $when }
    .text = L'analyse est prête : ce qui s'est cassé et ce que tu peux essayer.
    .button = Voir

pages-ups-new = Nouvelles versions sorties : { $n }
    .text = Avant de mettre à jour, je vérifie lesquelles vont avec tes autres mods.
    .button = Vérifier et mettre à jour
pages-ups-can = { $kind ->
        [mods] { $n ->
            [one] { $n } mod peut être mis à jour
           *[other] { $n } mods peuvent être mis à jour
        }
        [packs] { $n ->
            [one] { $n } pack de ressources peut être mis à jour
           *[other] { $n } packs de ressources peuvent être mis à jour
        }
        [shaders] { $n ->
            [one] { $n } shader peut être mis à jour
           *[other] { $n } shaders peuvent être mis à jour
        }
        [datapacks] { $n ->
            [one] { $n } pack de données peut être mis à jour
           *[other] { $n } packs de données peuvent être mis à jour
        }
       *[files] { $n ->
            [one] { $n } fichier peut être mis à jour
           *[other] { $n } fichiers peuvent être mis à jour
        }
    }
    .text = { $held ->
        [0] Rien d'obligatoire. Avant de mettre à jour, je te montre les nouveautés.
        [one] { $held } autre nouvelle version ne va pas encore avec tes autres mods.
       *[other] { $held } autres nouvelles versions ne vont pas encore avec tes autres mods.
    }
    .button = Mettre à jour { $n }
pages-ups-held = Nouvelles versions qui ne vont pas encore : { $n }
    .text = Elles ne marchent pas avec tes autres mods. Dès que quelque chose de nouveau sort, je revérifie.
    .button = Pourquoi ?
    .tip = Je te montre quels mods bloquent et ce que tu peux faire
pages-ups-look = Voir
pages-held = La nouvelle version ne va pas encore
    .tip = La version { $version } ne marche pas avec tes autres mods. Clique pour voir pourquoi.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $n } sur { $all } { $all ->
        [one] mise à jour sélectionnée
       *[other] mises à jour sélectionnées
    }
    .text = Avant de mettre à jour, je te montre les nouveautés.
    .button = Mettre à jour la sélection { $n }

pages-home-worlds = Tes mondes
    .about = Chaque monde se souvient des mods dont il a besoin
    .folder = Dossier du monde : « { $folder } »

pages-home-played = Joué { $when }

pages-home-world-open = Modifier / vérifier
pages-home-world-ok = Tous les mods sont là
    .tip = Tous les mods avec lesquels on a joué dans ce monde sont installés et activés.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Mods nécessaires
    .tip = N'entre pas dans ce monde sans mods : tout ce qui vient d'eux y disparaîtra. Choisis d'abord en haut une version du jeu avec mods.

pages-home-world-lacking = Il manque { $n } { $n ->
        [one] mod
       *[other] mods
    }
    .tip = N'entre pas encore dans ce monde : tout ce qui vient de ces mods y disparaîtra. Il faut : { $names }. Le bouton qui répare ça est plus haut, dans « À faire ».

pages-home-last = { $what } – { $when }

pages-home-undo = Restaurer
    .tip = Remettre comme avant. D'abord, je te montre ce qui va revenir exactement.

pages-home-history = Tout l'historique

pages-build-about = Tout ce qui est installé dans le jeu { $game }

pages-build-add = Ajouter du nouveau
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod depuis un fichier…
    .tip = J'installe ton propre mod depuis un fichier .jar – par exemple un fichier téléchargé sur le site de l'auteur. Je le vérifie d'abord, et ce n'est qu'après que je te demande. Tu peux aussi glisser le fichier dans la fenêtre.
pages-build-file-pack = Pack de ressources depuis un fichier…
    .tip = J'installe un pack de ressources depuis un fichier .zip – par exemple un fichier téléchargé sur le site de l'auteur. Ton fichier reste où il est. Tu peux aussi glisser le fichier dans la fenêtre.
pages-build-file-shader = Shader depuis un fichier…
    .tip = J'installe un shader depuis un fichier .zip – par exemple un fichier téléchargé sur le site de l'auteur. Ton fichier reste où il est. Tu peux aussi glisser le fichier dans la fenêtre.

pages-show-updates-n = Avec mises à jour · { $n }

pages-update-all = Tout mettre à jour { $n }
    .tip = Je mettrai à jour les fichiers activés dans cet onglet. Je te montrerai d'abord les nouveautés.

pages-libraries-fold = Bibliothèques · { $n }
    .show = Afficher
    .hide = Masquer

pages-notes = Pour info seulement : inutile d'y toucher

pages-notes-hint = Coche ce que tu veux retirer : tu peux en cocher plusieurs

pages-notes-unused = Bibliothèques en trop
    .count = { $n } { $n ->
        [one] bibliothèque
       *[other] bibliothèques
    } en trop
    .why = Elles servent à d'autres mods, mais aucun ne les utilise pour l'instant. Tu peux les retirer.

pages-notes-unknown = Mods qui ne viennent pas de Modrinth
    .count = { $n } { $n ->
        [one] mod qui ne vient
       *[other] mods qui ne viennent
    } pas de Modrinth
    .why = Tu les as téléchargés toi-même – sur CurseForge, GitHub ou le site de l'auteur ? Alors tout va bien. Si tu ne te rappelles pas d'où ils viennent, mieux vaut les retirer.

pages-notes-old = Pas mis à jour depuis longtemps
    .count = { $n } pas mis à jour depuis longtemps
    .why = Tant qu'ils marchent, tout va bien. S'ils ne marchent plus, le bouton « { care-similar } » aide à trouver un remplaçant.

pages-notes-rest = Le reste
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] note
           *[other] notes
        }
       *[no] et { $n } de plus
    }

pages-notes-years = Il y a plus { $years ->
        [1] d'un an
       *[other] de { $years } ans
    }

pages-notes-archived = Ses auteurs ne le développent plus

pages-notes-folder = Dossier « { $folder } » dans le dossier « { $mods } »
    .why = Il contient { $n } { $n ->
        [one] mod
       *[other] mods
    } : le jeu ne charge pas les mods des sous-dossiers

pages-notes-loader = { $loader } { $version } est sorti
    .why = Tu as { $have }.{ $how ->
        [launcher] {" "}C'est { $launcher } qui l'installe : tu peux le mettre à jour dans les réglages de l'instance.
        [own] {" "}Cette version du jeu semble avoir été réglée à la main, alors Modivi n'y touche pas : l'installateur en met une nouvelle à côté, sans les ajouts d'ici.
       *[here] {""}
    } Ce n'est pas obligatoire, mais certains nouveaux mods en ont besoin

pages-notes-format = { $kind ->
        [data] Pack de données du monde « { $world } » pour une autre version du jeu : il risque de ne pas marcher. Désactivé pour l'instant
       *[pack] Pour une autre version du jeu : certaines images risquent d'être fausses. Désactivé pour l'instant
    }

pages-notes-over = Remplace { $n } { $n ->
        [one] image
       *[other] images
    } de « { $other } ». C'est normal – c'est comme ça que marchent les packs

pages-notes-server = Ne sert que sur les serveurs : dans le jeu normal, il ne fait rien
pages-notes-clash = Risque de mal marcher avec « { $other } » – c'est ce qu'écrit l'auteur de l'un des deux
pages-notes-stray = Se trouve dans le dossier « { $folder } ». Le jeu n'en a pas besoin, et ça ne gêne pas
pages-notes-gone = Activé dans le jeu, mais son fichier est introuvable. Au lancement, le jeu le retirera lui-même de la liste

pages-notes-similar-tip = J'ouvre la page du mod à l'endroit des mods semblables

pages-remove-tip = { $n ->
    [1] Le fichier n'est pas supprimé – tu peux le remettre dans « { history-title } »
   *[other] Les fichiers ne sont pas supprimés – tu peux les remettre dans « { history-title } »
}

pages-issue-mod-page = Site du mod

pages-issue-mod-page-tip = J'ouvre dans le navigateur le site indiqué dans le fichier du mod lui-même :
    { $url }

pages-issue-loader-site = Site de { $loader }

pages-issue-loader-site-tip = J'ouvre dans le navigateur le site de { $loader }. Télécharge-y l'installateur, lance-le et choisis { $place ->
        [server] { common-install-server }, puis le dossier de ce serveur. L'installateur préviendra qu'il n'est pas vide : c'est normal
       *[game] { common-install-client }
    }. Tes mods restent où ils sont.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = J'ouvre dans le navigateur le site de { $loader }. Télécharge-y l'installateur et lance-le : la nouvelle version apparaîtra dans le launcher à côté de celle-ci. Tes mods restent où ils sont.
    { $url }

pages-search-hint = { $tab ->
    [packs] Chercher dans les packs de ressources ({ $keys })
    [shaders] Chercher dans les shaders ({ $keys })
    [datapacks] Chercher dans les packs de données ({ $keys })
   *[mods] Chercher dans les mods ({ $keys })
}
pages-found = Affichage : { $shown } sur { $all }
pages-found-layout = Affichage : { $shown } sur { $all }. On dirait qu'une autre disposition du clavier était active : je cherche « { $query } ».

pages-show-all = Tous

pages-show-updates = Avec mises à jour

pages-show-off = Désactivés

pages-show-unknown = Pas de Modrinth

pages-mismatch = Un mod nécessite une autre version de Minecraft.
pages-clash = Deux mods ne marchent pas ensemble.
pages-separate = Mise à jour classique. Le problème avec { $name } restera.
pages-problems = Avec problèmes
pages-no-problems = Aucun problème détecté
pages-sort-problems = Problèmes en premier
pages-review = Examiner
pages-later = Pour plus tard
pages-sort-name = Par nom

pages-sort-newest = Récents d'abord

pages-sort-biggest = Gros d'abord
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Affichage

pages-view-list = Simple liste

pages-view-series = Séries et extensions

pages-view-authors = Par auteur

pages-view-categories = Par catégorie

pages-bulk-hint = – coche des cases pour en activer, désactiver ou mettre à jour plusieurs d'un coup

pages-bulk-update = Mettre à jour ({ $n })

pages-empty-none = { $tab ->
    [packs] Pas encore de packs de ressources
    [shaders] Pas encore de shaders
    [datapacks] Pas encore de packs de données
   *[mods] Pas encore de mods
}
pages-empty-find = { $tab ->
    [packs] Trouver des packs de ressources
    [shaders] Trouver des shaders
    [datapacks] Trouver des packs de données
   *[mods] Trouver des mods
}
pages-empty-found = { $tab ->
    [packs] Aucun pack de ressources ne correspond à « { $query } »
    [shaders] Aucun shader ne correspond à « { $query } »
    [datapacks] Aucun pack de données ne correspond à « { $query } »
   *[mods] Aucun mod ne correspond à « { $query } »
}
    .text = Vérifie l'orthographe, ou cherche du nouveau sur Modrinth.
pages-empty-found-in = { $tab ->
    [packs] Dans « { $filter } », aucun pack de ressources ne correspond à « { $query } »
    [shaders] Dans « { $filter } », aucun shader ne correspond à « { $query } »
    [datapacks] Dans « { $filter } », aucun pack de données ne correspond à « { $query } »
   *[mods] Dans « { $filter } », aucun mod ne correspond à « { $query } »
}
pages-empty-show = { $show ->
    [updates] Pas de mises à jour : tout est à jour ici
    [off] Rien n'est désactivé : tout est activé ici
   *[unknown] Tout ici vient de Modrinth
}
pages-empty-show-all = Tout afficher
pages-empty-all = { $tab ->
    [packs] Chercher dans tous les packs de ressources ({ $n })
    [shaders] Chercher dans tous les shaders ({ $n })
    [datapacks] Chercher dans tous les packs de données ({ $n })
   *[mods] Chercher dans tous les mods ({ $n })
}
pages-empty-clear = Effacer la recherche
pages-empty-catalog = Chercher « { $query } » sur Modrinth

pages-group-world = Monde « { $name } »

pages-group-series = Série « { $name } »

pages-group-addons = « { $name } » et extensions

pages-group-other-authors = Autres auteurs

pages-group-no-category = Sans catégorie

pages-group-alone = Tout seuls

pages-row-spare = copie en trop : à côté, il y a { $version } – le jeu n'en prend qu'une
pages-row-not-mod = ne ressemble pas à un mod – le jeu ne le chargera pas
pages-row-not-mod-why = ne ressemble pas à un mod – le jeu ne le chargera pas ({ $why })

pages-row-unused = personne n'en a besoin pour l'instant

pages-row-needed = nécessaire pour : { $names }

pages-row-remove-tip = Je le mets dans la sauvegarde – tu peux le remettre dans « { history-title } »
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button } : { $name }

pages-crashes-none = Pas de plantage

pages-crashes-none-text = Si le jeu plante, tu verras ici ce qui s'est cassé, quels mods sont concernés et ce que tu peux essayer.

pages-crashes-calm = Tout est calme en ce moment

pages-crashes-calm-text = Les derniers plantages ne se sont plus répétés. Ci-dessous, ce qui s'est passé alors, au cas où.

pages-crashes-fresh = Le jeu a planté récemment : { $n } { $n ->
        [one] cause
       *[other] causes
    }

pages-crashes-fresh-text = Les plantages identiques sont regroupés. Pour chacun : ce qui s'est cassé, quels mods sont concernés et ce que tu peux essayer.

pages-crashes-old = Anciens plantages – ils ne se sont plus répétés ({ $n })
pages-crashes-new = Le jeu a planté. Ce qui s'est cassé et ce que tu peux essayer : dans « { main-nav-crashes } ».
pages-crashes-new-startup = Le jeu ne s'est pas lancé. Pourquoi et quoi faire : dans « { main-nav-crashes } ».

pages-crash-report = Le jeu a planté{ $n ->
        [1] {""}
       *[other] {" "}({ $n } fois)
    }

pages-crash-startup = Le jeu ne s'est pas lancé{ $n ->
        [1] {""}
       *[other] {" "}({ $n } fois)
    }

pages-crash-driver = Le pilote de la carte graphique a planté{ $n ->
        [1] {""}
       *[other] {" "}({ $n } fois)
    }

pages-crash-memory-out = L'ordinateur n'avait plus assez de mémoire{ $n ->
        [1] {""}
       *[other] {" "}({ $n } fois)
    }

pages-crash-open-log = Ouvrir le journal

pages-crash-open-report = Ouvrir le rapport

pages-crash-open-tip = S'ouvre dans le Bloc-notes

pages-crash-open-gz-tip = Je montre le fichier dans son dossier : il est compressé

pages-crash-where = Là où ça s'est cassé : { $kind ->
        [block] bloc
        [mob] créature
        [item] objet
       *[picture] image
    } « { $name } »

pages-crash-suspects = Qui est concerné

pages-crash-pack = pack de ressources : il change ce sur quoi le jeu a planté, et il était alors activé

pages-crash-pack-off-tip = Je désactive le pack dans les options du jeu. Un bouton permet de le réactiver.

pages-crash-calm = Après cela, tu as encore joué { $n } fois, et le plantage ne s'est pas répété.

pages-crash-after = Les plantages ont commencé après des changements { $ago } : { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}et { $rest } autres
    }. Si tout marchait avant, remets comme avant.

pages-crash-undo = Remettre comme avant

pages-crash-changed-since = Après ce plantage, tu as déjà changé des mods ({ $ago }). Lance le jeu et regarde si le plantage se répète.

pages-crash-later = Après cela, le jeu s'est lancé, mais il n'y a pas encore eu de partie où tu es entré dans un monde puis sorti tranquillement. Dès qu'il y en aura une, ce plantage rejoindra les anciens.

pages-crash-came-back = Ce plantage avait déjà disparu, puis il est revenu.

pages-crash-details = Détails
pages-crash-hide = Masquer sur l'accueil
pages-crash-show = Afficher sur l'accueil
pages-crash-started = Le jeu a démarré depuis.

pages-crash-shaders = Shaders pendant les plantages : { $list }

pages-crash-shaders-off = désactivés

pages-crash-memory = Le jeu avait jusqu'à { $memory } de mémoire

pages-crash-mib = Mo

pages-crash-times = Quand : { $list }

pages-changed-none = Depuis la dernière partie sans plantage ({ $calm }), les mods et les packs de ressources n'ont pas changé.

pages-changed-head = Ce qui a changé depuis la dernière partie sans plantage ({ $calm })

pages-changed-pack-on = Pack de ressources « { $name } » activé

pages-changed-pack-off = Pack de ressources « { $name } » désactivé

pages-changed-added-mod = Mod « { $name } » { $version } ajouté

pages-changed-added-library = Bibliothèque « { $name } » { $version } ajoutée

pages-changed-removed-mod = Mod « { $name } » retiré

pages-changed-removed-library = Bibliothèque « { $name } » retirée

pages-changed-version = « { $name } » : c'était la version { $then }, c'est maintenant { $now }

pages-changed-suspect = il est aussi concerné par le plantage

pages-changed-versions-tip = Tu peux revenir à l'ancienne version { $version }

pages-changed-more = et { $n } { $n ->
        [one] changement de plus
       *[other] changements de plus
    }

pages-tip-memory = Mettre { $gb } Go

pages-tip-memory-tip = Je change la mémoire dans ta configuration du launcher. Tu peux annuler dans « { history-title } ».

pages-tip-copy-path = Copier le chemin

pages-tip-copied = Copié

pages-tip-graphics = Paramètres graphiques

pages-tip-graphics-tip = Les paramètres graphiques de Windows vont s'ouvrir

pages-tip-versions-tip = Installer une autre version de ce mod

pages-tip-cleanup-tip = Voir ce qui prend de la place, et supprimer l'ancien

pages-why-named = le chargeur de mods l'a nommé

pages-why-owner = { $kind ->
        [block] c'est son bloc
        [mob] c'est sa créature
        [item] c'est son objet
        [picture] c'est son image
       *[other] ça vient de lui
    }

pages-why-code = son code tournait au moment de l'erreur

pages-why-mixin = il a intégré son code dans le jeu là où il s'est cassé

pages-why-engine = presque toutes les erreurs passent par lui – il est rarement en cause

pages-why-gone = n'est pas installé en ce moment

pages-why-updated = mis à jour depuis : c'était { $then }, c'est { $now }

pages-authors-looking = Je cherche si les auteurs du mod connaissent cette erreur…

pages-authors-search = Chercher chez les auteurs du mod

pages-authors-search-tip = Je cherche des signalements d'erreur semblables sur la page GitHub du mod

pages-authors-error = Ça n'a pas marché : la recherche chez les auteurs a échoué – { $error }

pages-authors-none = Je n'ai trouvé aucun signalement semblable chez les auteurs du mod.

pages-authors-open = Ouvrir la page des bugs du mod

pages-authors-open-tip = Là, tu peux parler du plantage aux auteurs

pages-authors-known = Les auteurs du mod connaissent cette erreur

pages-authors-alike = Les auteurs ont quelque chose de semblable – c'est peut-être ça

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] pas encore corrigée
        [fixed] marquée comme corrigée : une nouvelle version du mod aidera
       *[closed] fermée sans correction
    } · mise à jour { $when }

pages-settings-mod-tip = Les réglages de ce mod – les mêmes que dans le mod lui-même

pages-settings-shader-tip = Les réglages de ce shader – les mêmes que dans Iris

pages-one-shader = Choisis un seul shader. Un seul peut être actif à la fois.

pages-fix-wait = Les corrections sont déjà en attente ou les versions sont épinglées.
