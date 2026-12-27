# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portails
    .tip = Portails vers le Nether et retour. Le nombre à droite indique combien il y en a. Clique sur un portail de la carte pour voir où il mène.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portail vers le Nether
        [overworld] Portail vers la Surface
       *[other] Portail du Nether
    }
world_portal-looking = Je regarde où mène le portail…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Portail lié dans le Nether : vers x { $x }, z { $z }
       *[overworld] Portail lié à la Surface : vers x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Il y a déjà un portail là-bas : x { $x }, z { $z }. Le jeu t'y mènera
world_portal-none = Pas de portail à proximité : le jeu en construira un nouveau
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Personne n'est encore allé dans le Nether. Quand tu entreras dans ce portail, le jeu construira le portail lié vers x { $x }, z { $z }
       *[overworld] Personne n'est encore allé à la Surface. Quand tu entreras dans ce portail, le jeu construira le portail lié vers x { $x }, z { $z }
    }
world_portal-show = Montrer
    .tip = { $to ->
        [nether] Ouvrir le Nether à cet endroit
       *[overworld] Ouvrir la Surface à cet endroit
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] Dans le Nether, cet endroit est vers x { $x }, z { $z }
       *[overworld] À la Surface, cet endroit est vers x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Un portail de la Surface mène ici
       *[nether] Un portail du Nether mène ici
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Ici, le jeu cherche un portail : { $n } { $n ->
        [one] bloc
       *[other] blocs
    } de chaque côté
world_portal-taken = Le jeu te mènera à ce portail

## More of a portal in a chunk's card
world_portal-gone = Il n'y a plus de portail ici : il a été cassé après que Modivi a lu la carte.
world_portal-one = Portail en x { $x }, y { $y }, z { $z }
world_portal-unseen = Le jeu ne voit pas ce portail : il manque dans les registres du monde. Ça arrive quand des programmes ont modifié le monde. Éteins-le et rallume-le, et le jeu le verra.
world_portal-either = Deux portails sont aussi proches l'un que l'autre : le jeu prendra l'un des deux
world_portal-depends = Ça dépend d'où tu te tiens dans le portail :
world_portal-way = { $end ->
        [west] au bord ouest :
        [east] au bord est :
        [north] au bord nord :
        [south] au bord sud :
       *[some] dans une partie :
    } { $what ->
        [place] vers le portail de l'endroit
        [own] vers ton nouveau portail
        [portal] vers le portail en x { $x }, y { $y }, z { $z }
        [either] vers l'un de deux portails aussi proches en x { $x }, y { $y }, z { $z }
       *[new] le jeu en construira un nouveau en x { $x }, z { $z }
    }
world_portal-mine = À casser
world_portal-mine-place = Ton portail
world_portal-mine-new = Ton nouveau portail

## «Где строить портал», the planner
world_portal-plan = Où construire un portail
    .tip = Montre où construire un portail pour qu'il mène à l'aller et au retour, en une paire
world_portal-plan-off = Les portails du Nether ne mènent qu'entre la Surface et le Nether : Modivi ne calcule pas l'End ni les dimensions des mods
world_portal-done = Terminé
    .tip = Fermer « { world_portal-plan } » (Échap)
world_portal-at = { $side ->
        [nether] Portail dans le Nether
       *[overworld] Portail à la Surface
    }
world_portal-field = { $of ->
        [own] Ton nouveau portail, { $k }
       *[place] Endroit, { $k }
    }
world_portal-field-y = La hauteur de tes pieds dans le portail (la rangée du bas de l'ouverture), comme Y sur l'écran F3
world_portal-copy = Copier
world_portal-copied = Copié
world_portal-copy-named = { $button } : x { $x }, y { $y }, z { $z }
world_portal-pick = Ou choisis un portail
world_portal-pick-row = x { $x }, z { $z } : { $n } { $n ->
        [one] bloc
       *[other] blocs
    }
world_portal-ready = Portail existant { $w } × { $h }, le long de { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Depuis le joueur : { $nether } { $nether ->
                [one] bloc
               *[other] blocs
            } par le Nether ; à la Surface, ça fait { $walk }
           *[spawn] Depuis le point d'apparition : { $nether } { $nether ->
                [one] bloc
               *[other] blocs
            } par le Nether ; à la Surface, ça fait { $walk }
        }
       *[overworld] { $from ->
            [player] Depuis le joueur : { $walk } { $walk ->
                [one] bloc
               *[other] blocs
            } à pied ou environ { $nether } par le Nether
           *[spawn] Depuis le point d'apparition : { $walk } { $walk ->
                [one] bloc
               *[other] blocs
            } à pied ou environ { $nether } par le Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] Dans le Nether
       *[overworld] À la Surface
    }
world_portal-build = Construis le portail ici : x { $x }, y { $y }, z { $z }
world_portal-square = [Où le jeu cherche](term-portal-search) : un carré de { $n } × { $n } autour de ce point, à toute hauteur
world_portal-empty = Pas de portail ici : le jeu en construira un nouveau à côté du point
world_portal-row = Portail en x { $x }, y { $y }, z { $z } : à { $n } { $n ->
        [one] bloc
       *[other] blocs
    } { $to ->
        [place] de l'endroit
       *[point] du point
    }{ $taken ->
        [yes] , le jeu le prendra
       *[no] {""}
    }
world_portal-break = Je le casse
    .tip = Calcule comme si ce portail n'existait pas, et explique comment l'enlever
world_portal-own = Je construis le mien ici
    .tip = Ajoute au plan un nouveau portail 2 × 3 dans un cadre 4 × 5 à ce point. Déplace-le avec les champs ou avec « { world_portal-own-elsewhere } ».
world_portal-along = Le long de { $axis }
world_portal-floor-fair = Personne n'y est encore allé : en fair-play, Modivi ne montre pas quel sol il y a
world_portal-floor-here = Posé sur le sol : Y { $y }
world_portal-floor = Sol tout près : Y { $y }, { $n } { $way ->
        [higher] plus haut
       *[lower] plus bas
    } que le point
world_portal-floor-set = Poser sur le sol
world_portal-floor-none = Pas de sol près du point
world_portal-lava = Il y a de la lave sous cet endroit
world_portal-show-there = { $side ->
        [nether] Montrer dans le Nether
       *[overworld] Montrer à la Surface
    }
world_portal-show-place = Montrer l'endroit
world_portal-failed = Impossible de lire le monde : je réessaierai
world_portal-to-there = Aller : { $what ->
        [place] vers le portail de l'endroit
        [own] vers ton nouveau portail
        [portal] vers le portail en x { $x }, y { $y }, z { $z }
        [either] vers l'un de deux portails aussi proches en x { $x }, y { $y }, z { $z }
       *[new] le jeu en construira un nouveau en x { $x }, z { $z }
    }
world_portal-to-there-depends = Aller : ça dépend d'où tu te tiens dans le portail
world_portal-back-from = Depuis le portail en x { $x }, y { $y }, z { $z } :
world_portal-back = Retour : { $what ->
        [place] ici même, la paire concorde
        [own] vers ton nouveau portail : c'est un [portail à sens unique](term-portal-one-way)
        [portal] vers le portail en x { $x }, y { $y }, z { $z } : c'est un [portail à sens unique](term-portal-one-way)
        [either] vers l'un de deux portails aussi proches en x { $x }, y { $y }, z { $z } : c'est peut-être un [portail à sens unique](term-portal-one-way)
       *[new] le jeu en construira un nouveau en x { $x }, z { $z } : c'est un [portail à sens unique](term-portal-one-way)
    }
world_portal-back-depends = Retour : ça dépend d'où tu te tiens dans le portail
world_portal-pair-ok = La paire concorde
world_portal-fix-build = Pour que la paire concorde, construis ton portail pile en x { $x }, y { $y }, z { $z }
world_portal-fix-break = Pour que la paire concorde, casse le portail { $side ->
        [nether] du Nether
       *[overworld] de la Surface
    } en x { $x }, y { $y }, z { $z }
world_portal-fix-none = Une seule étape ne suffit pas pour faire une paire : essaie un autre endroit ou casse des portails proches
world_portal-changes = Ce qui change aussi :
world_portal-change = { $side ->
        [nether] Le portail du Nether
       *[overworld] Le portail de la Surface
    } en x { $x }, z { $z } mènera { $will ->
        [place] vers le portail de l'endroit
        [own] vers ton nouveau portail
        [portal] vers le portail en x { $wx }, z { $wz }
        [new] vers un nouveau portail construit par le jeu
       *[some] à des endroits différents, selon où tu te tiens
    }, et non { $was ->
        [place] vers le portail de l'endroit
        [own] vers ton nouveau portail
        [portal] vers le portail en x { $ox }, z { $oz }
        [new] vers un nouveau portail que le jeu construirait
       *[some] à des endroits différents
    }
world_portal-note = Casser le portail { $side ->
        [nether] du Nether
       *[overworld] de la Surface
    } en x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] En ce moment, le portail en x { $px }, z { $pz } y mène
        [here] À { $n } { $n ->
            [one] bloc
           *[other] blocs
        } de l'endroit
       *[near] À { $n } { $n ->
            [one] bloc
           *[other] blocs
        } du point où mènera ton portail
    }
world_portal-note-take = Prends un briquet ou une charge de feu et 10 blocs d'obsidienne. Si tu casses le portail de l'autre côté, il n'y a plus de retour tant que tu n'en allumes pas un nouveau.
world_portal-note-pick = Le plus rapide pour casser le cadre, c'est une pioche en diamant ou une pioche en netherite : environ 9 secondes par bloc ; avec une pioche en fer, environ 40 secondes, à la main, environ 4 minutes. Casse n'importe quel bloc du cadre sauf un coin.
world_portal-note-order = Construis et allume d'abord ton portail, puis casse celui-ci : comme ça, il y a toujours un chemin de retour.
world_portal-saved = Tout est comme à la dernière sauvegarde du monde. Seuls la Surface et le Nether comptent : Modivi ne calcule pas l'End ni les dimensions des mods.
world_portal-live = Le jeu est ouvert : il sauvegarde le monde toutes les 5 minutes et, en solo, aussi en pause (Échap). Un portail que tu viens d'allumer ou de casser, Modivi le verra après la sauvegarde.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Un portail
world_portal-mode-road = Chemin par le Nether
    .tip = Deux endroits de la Surface et le chemin entre eux par le Nether : où construire les portails, quelle distance et dans quelle direction
world_portal-route-end = { $n ->
        [1] Départ
       *[other] Arrivée
    }
world_portal-route-at = { $built ->
        [yes] portail en x { $x }, y { $y }, z { $z }
       *[no] nouveau portail en x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Plus
    .tip = Ouvrir cet endroit dans « { world_portal-mode-one } » : les portails proches, « { world_portal-break } », le sol, quoi emporter
world_portal-route-of = Endroit { $n } du chemin par le Nether
world_portal-route-pair = { $how ->
        [ok] La paire concorde : dans le Nether, en x { $x }, y { $y }, z { $z }
        [own] La paire concorde : dans le Nether, ton nouveau portail en x { $x }, y { $y }, z { $z }
        [new] Pas encore de portail dans le Nether : le jeu en construira un à moins de 16 blocs de x { $x }, y { $y }, z { $z }. Où exactement, impossible de le dire à l'avance
        [cross] La paire ne concorde pas : dans le Nether, le jeu t'emmènera au portail de l'endroit { $other } en x { $x }, y { $y }, z { $z }
        [cross-back] La paire ne concorde pas : au retour, le jeu t'emmène à l'endroit { $other }
        [back] La paire ne concorde pas : au retour, le jeu t'emmène au portail en x { $x }, y { $y }, z { $z } : c'est un [portail à sens unique](term-portal-one-way)
        [back-new] La paire ne concorde pas : au retour, le jeu construit un nouveau portail en x { $x }, z { $z } : c'est un [portail à sens unique](term-portal-one-way)
        [either] Dans le Nether, l'un de deux portails aussi proches en x { $x }, y { $y }, z { $z } : lequel le jeu prendra, impossible de le dire à l'avance
       *[depends] Où mène le portail dépend de l'endroit où tu te tiens dedans : vois « { world_portal-route-details } »
    }
world_portal-route-passed = { $far ->
        [yes] Le jeu ne trouvera pas ton nouveau portail : il est à plus de 16 blocs du point x { $x }, z { $z }
       *[no] Le jeu ne prendra pas ton nouveau portail : le portail en x { $x }, y { $y }, z { $z } est plus près du point
    }
world_portal-route-cross = Les bouts vont se mélanger : les carrés où le jeu cherche les portails des endroits 1 et 2 dans le Nether se chevauchent.
world_portal-route-fragile = Les carrés de recherche des endroits 1 et 2 dans le Nether se chevauchent. Tant que le portail de l'endroit { $n } reste dans le Nether, les paires concordent. Si tu le casses, l'endroit { $n } mènera au portail de l'endroit { $other }.
world_portal-route-edge = { $way ->
        [there] Le point de l'endroit { $n } dans le Nether bute sur la bordure du monde : le jeu le gardera au bord.
       *[back] Le retour de l'endroit { $n } bute sur la bordure du monde : le jeu gardera le point au bord, et la paire risque de ne pas concorder.
    }
world_portal-route-title = Le chemin dans le Nether
world_portal-route-straight = Tout droit : { $n } { $n ->
        [one] bloc
       *[other] blocs
    } vers le { $dir ->
        [n] nord
        [ne] nord-est
        [e] est
        [se] sud-est
        [s] sud
        [sw] sud-ouest
        [w] ouest
       *[nw] nord-ouest
    }
    .tip = Tourne-toi jusqu'à ce que le premier nombre de la ligne Facing de l'écran F3 soit environ { $yaw }. Au retour, environ { $back }.
world_portal-route-height = { $way ->
        [up] { $n } plus haut
        [down] { $n } plus bas
       *[flat] À plat
    } : les portails du Nether sont à la hauteur { $a } et { $b }
world_portal-route-height-unknown = La hauteur du chemin sera connue quand les portails du Nether seront là
world_portal-route-axes = Le long de x et z : { $n } { $n ->
        [one] bloc
       *[other] blocs
    } : vers l'{ $xdir ->
        [e] est
       *[w] ouest
    } jusqu'à x { $x }, puis vers le { $zdir ->
        [s] sud
       *[n] nord
    } jusqu'à z { $z }
world_portal-route-compare = Par le Nether, c'est { $k } fois plus court : tout droit à la Surface, ça fait { $w } { $w ->
        [one] bloc
       *[other] blocs
    }
world_portal-route-compare-not = { $way ->
        [little] Par le Nether, c'est à peine plus court
       *[not] Par le Nether, ce n'est pas plus court
    } : tout droit à la Surface, ça fait { $w } { $w ->
        [one] bloc
       *[other] blocs
    }
world_portal-route-run = En courant : environ { $fast } { $fastm ->
        [yes] { $fast ->
            [one] minute
           *[other] minutes
        }
       *[no] { $fast ->
            [one] seconde
           *[other] secondes
        }
    } au lieu de { $slow } { $slowm ->
        [yes] { $slow ->
            [one] minute
           *[other] minutes
        }
       *[no] { $slow ->
            [one] seconde
           *[other] secondes
        }
    }
world_portal-route-both = Pour que les deux paires concordent à coup sûr, construis tes propres portails dans le Nether pile aux points.
world_portal-route-build-both = Je construis les deux
world_portal-route-over = { $n } { $n ->
        [one] bloc
       *[other] blocs
    } par la Surface
world_portal-route-overlap = Les carrés se chevauchent
world_portal-route-ok = Les deux paires concordent
world_portal-route-bad = Endroit { $n } : la paire ne concorde pas

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Place l'endroit 1 : d'où tu pars
           *[other] Place l'endroit 2 : où tu vas
        }
        [point-again] { $n ->
            [1] Déplace l'endroit 1 : d'où tu pars
           *[other] Déplace l'endroit 2 : où tu vas
        }
        [place] Place l'endroit du portail
        [place-again] Déplace l'endroit du portail
        [own] { $side ->
            [nether] Place ton propre portail dans le Nether
           *[overworld] Place ton propre portail à la Surface
        }
       *[point-own] Place ton propre portail de l'endroit { $n } dans le Nether
    }
world_portal-put-how = { $how ->
        [map] Clique sur la carte ou sur un portail.
        [keys] Les flèches déplacent la carte, Entrée le place sur la croix au milieu.
        [square] Clique dans le carré : c'est là que le jeu le trouvera.
        [block] Clique sur un bloc.
        [aim] Vise un bloc avec la croix et clique, ou appuie sur Entrée.
       *[catch] Clique sur la vue pour regarder avec la souris. Puis vise un bloc avec la croix et clique. Ou appuie tout de suite sur Entrée : le bloc au milieu.
    } { $esc ->
        [mouse] Échap libère la souris.
        [again] Échap laisse comme c'était.
       *[off] Échap annule.
    }
world_portal-put-elsewhere = { $what ->
        [point] Les endroits du chemin se placent à la Surface.
        [place] { $side ->
            [nether] Cet endroit est dans le Nether.
           *[overworld] Cet endroit est à la Surface.
        }
       *[own] { $side ->
            [nether] Ton propre portail se place dans le Nether.
           *[overworld] Ton propre portail se place à la Surface.
        }
    }
world_portal-put-here = { $at ->
        [portal] Ici : le portail en x { $x }, y { $y }, z { $z }
        [gem] Ici : le portail du chunk en x { $x }, z { $z }
        [solid] Ici : { $name }, x { $x }, y { $y }, z { $z }
        [spot] Ici : x { $x }, y { $y }, z { $z }
       *[block] Ici : x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Laissé comme c'était
       *[no] Rien n'a été placé
    }
world_portal-again = Déplacer
world_portal-put-start = Placer
world_portal-player = Position du joueur
    .tip = Là où était le joueur à la dernière sauvegarde du monde
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Par coordonnées
world_portal-typed = Coordonnée { $k }
world_portal-own-elsewhere = Je le place ailleurs
world_portal-own-at-point = Au point x { $x }, z { $z }
world_portal-place-word = Endroit du portail
world_portal-route-state = { $state ->
        [put] je le place
        [again] je le déplace
        [wait] après l'endroit { $n }
       *[none] pas placé
    }
world_portal-route-later = Le chemin apparaîtra quand les deux endroits seront placés.
world_portal-route-own = Ton propre portail dans le Nether · je le place
world_portal-route-badge = { $n ->
        [1] Endroit 1, d'où tu pars. Clique pour le déplacer.
       *[other] Endroit 2, où tu vas. Clique pour le déplacer.
    }
world_portal-route-click = Pour déplacer un endroit : « { world_portal-again } » dans la fiche, ou un clic sur son icône sur la carte. Les fiches des chunks reviennent quand tu cliques sur « { world_portal-done } ».
world_portal-click = Pour déplacer l'endroit ou ton propre portail, utilise les boutons de la fiche. Les fiches des chunks reviennent quand tu cliques sur « { world_portal-done } ».
