study_view-name = Examiner
    .tip = Une règle et un cadre : combien de blocs séparent deux endroits, ce qu'il y a dans le cadre, où est le minerai et ce qui pousse.
study_view-done = Terminé
    .tip = Fermer la règle et le cadre (Échap)
study_view-ruler = Règle
study_view-frame = Cadre
study_view-hint = { $mode ->
        [fly] Vise un bloc avec le réticule et clique ou appuie sur Entrée :
       *[orbit] Clique sur un bloc, ou pointe-le et appuie sur Entrée :
    } { $what ->
        [ruler] { $step ->
            [second] ce sera le second point de la règle.
           *[first] ce sera le premier point de la règle.
        }
       *[frame] { $step ->
            [second] ce sera le second coin du cadre.
           *[first] ce sera le premier coin du cadre.
        }
    } { $mode ->
        [fly] Échap libère la souris, encore Échap ferme.
       *[orbit] Échap ferme.
    }

study_view-said-point = Point : x { $x }, y { $y }, z { $z }
study_view-said-frame = Cadre de { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Point { $n } : x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Clique sur deux blocs et la règle montrera la distance entre eux.
study_view-diff = Différence
study_view-with-ends = Blocs, extrémités comprises
study_view-along-x = Sur x (est–ouest)
study_view-along-y = Sur y (hauteur)
study_view-along-z = Sur z (sud–nord)
study_view-straight = En ligne droite : { $tenth ->
        [0] { $whole } { $whole ->
            [one] bloc
           *[other] blocs
        }
       *[other] { $whole },{ $tenth } blocs
    }
study_view-copy-points = Coordonnées
    .tip = Copier les coordonnées des deux points
study_view-go-second = Aller au second point
    .tip = La vue 3D se déplace jusqu’au second point.
study_view-reset = Réinitialiser
study_view-copied = Copié

study_view-frame-hint = Clique sur deux blocs : ce seront les coins du cadre. Tout ce qui est dedans est compté, même dans la roche.
study_view-frame-second = Clique maintenant sur le second coin.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] case
       *[other] cases
    }
study_view-sides = Côtés
    .tip = Déplacer chaque côté du cadre d'un nombre exact de blocs
study_view-new = Nouveau cadre
    .tip = Retirer ce cadre et en poser un autre
study_view-edge = Le cadre ne peut pas aller plus loin : les blocs chargés s'arrêtent là. Déplace la vue ou choisis une zone plus grande dans « { world_map-3d-looks } ».
study_view-reading = Je compte ce qu'il y a dedans…
study_view-west = Ouest
study_view-east = Est
study_view-bottom = Bas
study_view-top = Haut
study_view-north = Nord
study_view-south = Sud
study_view-less = { $side } : un bloc de moins
study_view-more = { $side } : un bloc de plus
study_view-handle = { $side } : fais glisser pour déplacer ce côté du cadre

study_view-tab-blocks = Blocs · { $n }
study_view-tab-things = Objets · { $n }
study_view-tab-ore = Minerai · { $n }
study_view-tab-farm = Ferme

study_view-row-read = { $name } : { $n }
study_view-row-read-more = { $name } : { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] pile
           *[other] piles
        }
       *[other] { $stacks } { $stacks ->
            [one] pile
           *[other] piles
        } et { $rest }
    }
study_view-copy-list = Copier en liste
    .tip = Copier la liste pour la coller dans des notes ou un chat

study_view-total = En tout { $n } { $n ->
        [one] bloc
       *[other] blocs
    } : { $slots } { $slots ->
        [one] emplacement
       *[other] emplacements
    }{ $fits ->
        [1] , ça tient dans l'inventaire.
       *[0] , soit { $boxes } { $boxes ->
            [one] boîte de Shulker
           *[other] boîtes de Shulker
        }.
    }
study_view-blocks-note = Compté comme dans le jeu : une porte ou un lit est un objet pour deux cases, une dalle double compte pour deux dalles. L'air, l'eau et la lave ne comptent pas.

study_view-holders = { $n } { $n ->
        [one] conteneur
       *[other] conteneurs
    } dans le cadre
study_view-things-note = Avec le contenu des boîtes de Shulker. Clique sur un objet et le cadre montrera où il se trouve.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = surtout à { $at }
study_view-ore-by-height = { $name } selon la hauteur
study_view-ore-deep = Dont dans l'ardoise des abîmes : { $n }
study_view-ore-all = Montrer tous les minerais
study_view-ore-note = Dans le cadre, seul le minerai est visible. Clique sur un minerai : il restera seul, et en dessous tu verras à quelles hauteurs il se trouve.

study_view-mobs = Animaux et créatures
study_view-young = { $n ->
        [one] { $n } petit
       *[other] { $n } petits
    }
study_view-crops = Cultures
study_view-ripe = { $n ->
        [one] { $n } mûr
       *[other] { $n } mûrs
    }
study_view-farm-note = Mûr veut dire prêt à être récolté.

study_view-saved = Tout est comme à la dernière sauvegarde du monde.
