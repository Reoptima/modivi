# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Noir
        [cat-black] Noir et blanc
        [cat-british_shorthair] British shorthair
        [cat-calico] Calico
        [cat-jellie] Jellie
        [cat-persian] Persan
        [cat-ragdoll] Ragdoll
        [cat-red] Roux
        [cat-siamese] Siamois
        [cat-tabby] Tigré
        [cat-white] Blanc
        [wolf-ashen] Cendré
        [wolf-black] Noir
        [wolf-chestnut] Châtain
        [wolf-pale] Pâle
        [wolf-rusty] Rouille
        [wolf-snowy] Neigeux
        [wolf-spotted] Tacheté
        [wolf-striped] Rayé
        [wolf-woods] Des bois
        [frog-cold] Froide
        [frog-temperate] Tempérée
        [frog-warm] Chaude
       *[other] { $name }
    }

## The tab

advancements-reading = Lecture des progrès du jeu et des mods…
advancements-lost = Le fichier du jeu est introuvable, et c'est lui qui contient les noms et les conditions des progrès. Lance le jeu une fois, puis rouvre le monde.
advancements-old = Cette version du jeu n'a pas encore ce genre de progrès : ils sont apparus dans la version 1.12.
advancements-empty = Ce jeu n'a aucun progrès qui porte un nom.
advancements-page-left = Ce qui reste
advancements-page-days = Historique
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Bilan du monde…
    .tip = Une image à garder ou à montrer aux amis : une vue de ce monde, des chiffres et des progrès.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Progrès de : { $name }
advancements-you = c'est toi
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Autres joueurs

## The tiles and the lists

advancements-all = Tout ensemble
advancements-of = { $n } sur { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = { $n ->
        [one] { $n } autre mod
       *[other] { $n } autres mods
    }
advancements-rest = { $n } de plus
advancements-nearly = Presque fini
advancements-nearly-none = Rien n'est encore commencé. Choisis le jeu ou un mod en haut pour voir tout ce qu'on peut accomplir.
advancements-hidden = Progrès cachés : { $n }. Le jeu les montrera une fois réalisés.
advancements-unknown = { $n ->
        [one] { $n } autre progrès est réalisé, mais son nom n'est pas ici : il vient sans doute d'un mod qui n'est plus
       *[other] { $n } autres progrès sont réalisés, mais leurs noms ne sont pas ici : ils viennent sans doute de mods qui ne sont plus
    } dans le jeu.

## One advancement

advancements-done = réalisé
advancements-done-on = réalisé le { $date }
advancements-date = { $date } { $year }
advancements-not-yet = pas encore
advancements-left = { $n ->
        [one] reste { $n }
       *[other] restent { $n }
    }
advancements-found = { $n } sur { $all } faits
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Il manque : { $names }
advancements-lacking = Ce qui manque
advancements-any = Un seul suffit
advancements-or = { $a } ou { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } ou { $n } autres au choix
advancements-show = Montrer
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] à manger
        [beat] à vaincre
        [breed] à faire se reproduire
        [tame] à apprivoiser
        [get] à obtenir
        [make] à fabriquer
        [put] à placer
       *[visit] à visiter
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] bloc
       *[other] blocs
    } vers { $dir ->
        [n] le nord
        [ne] le nord-est
        [e] l'est
        [se] le sud-est
        [s] le sud
        [sw] le sud-ouest
        [w] l'ouest
       *[nw] le nord-ouest
    }
advancements-land-here = tout près
advancements-land-seen = présent sur les terres explorées
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim } : { $way }
advancements-land-none = absent des terres explorées
advancements-land-under = sous terre, invisible sur la carte
advancements-land-looking = recherche sur la carte…
advancements-fair = Le fair-play est activé : on ne cherche que là où des joueurs sont déjà passés.

## The days

advancements-days-none = Les jours où des progrès ont été réalisés apparaîtront ici.
advancements-day = { $n } progrès
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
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
       *[12] décembre
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] lundi
        [2] mardi
        [3] mercredi
        [4] jeudi
        [5] vendredi
        [6] samedi
       *[7] dimanche
    }
