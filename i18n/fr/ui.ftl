ui-tag-beta = {" "}(bêta)

ui-tag-alpha = {" "}(alpha)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Maj

ui-short-list = { $names } et { $rest } { $rest ->
        [one] autre
       *[other] autres
    }
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, mises à jour : { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Sera disponible dans { $n } { $n ->
        [one] seconde
       *[other] secondes
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Patiente encore { $n } { $n ->
        [one] seconde
       *[other] secondes
    } : le bouton marchera quand la ligne dessus sera pleine.
ui-waiting = Patiente un peu
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n } %
ui-back-keys = Tu peux aussi appuyer sur Alt + flèche gauche, ou sur le bouton latéral « retour » de la souris.

ui-failed-start = Ça n'a pas marché

ui-category-adventure = Aventure

ui-category-cursed = Insolite

ui-category-decoration = Décoration

ui-category-economy = Économie

ui-category-equipment = Équipement

ui-category-food = Nourriture

ui-category-game-mechanics = Mécaniques de jeu

ui-category-library = Bibliothèques

ui-category-magic = Magie

ui-category-management = Gestion

ui-category-minigame = Mini-jeux

ui-category-mobs = Créatures

ui-category-optimization = Optimisation

ui-category-social = Social

ui-category-storage = Stockage

ui-category-technology = Technologie

ui-category-transportation = Transport

ui-category-utility = Utilitaires

ui-category-worldgen = Génération du monde

ui-sides-both-optional = dans le jeu ; sur le serveur, au choix

ui-sides-both = dans le jeu et sur le serveur

ui-sides-client = seulement dans le jeu : [mod côté client](term-client-mod)

ui-sides-server = seulement sur le serveur : [mod côté serveur](term-server-mod)

ui-sides-client-plain = seulement dans le jeu

ui-sides-server-plain = seulement sur le serveur

ui-count-millions = { $whole },{ $tenth } M

ui-count-thousands = { $n } k
ui-thousands = {"\u00A0"}

ui-size-gb = { $whole },{ $tenth } Go

ui-size-mb = { $n } Mo

ui-size-kb = { $n } Ko

ui-day = { $day ->
        [1] 1er
       *[other] { $day }
    } { $month ->
        [1] janvier
        [2] février
        [3] mars
        [4] avril
        [5] mai
        [6] juin
        [7] juillet
        [8] août
        [9] septembre
        [10] octobre
        [11] novembre
        [12] décembre
       *[other] {""}
    }

ui-ago-now = à l'instant

ui-ago-minutes = il y a { $n } { $n ->
        [one] minute
       *[other] minutes
    }

ui-ago-hours = il y a { $n } { $n ->
        [one] heure
       *[other] heures
    }

ui-ago-days = il y a { $n } { $n ->
        [one] jour
       *[other] jours
    }

ui-files = { $n } { $n ->
        [one] fichier
       *[other] fichiers
    }

ui-size-mb-tenths = { $whole },{ $tenth } Mo
ui-retry = Réessayer
ui-details = Détails
ui-copy = Copier

ui-wait-skip = Ne plus attendre
    .tip = Le bouton marchera tout de suite, et la question restera. Tu peux remettre l'attente dans « { setup-title } ».
