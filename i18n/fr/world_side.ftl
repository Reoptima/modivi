# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Ce monde n'a pas encore de terrain : personne n'y a joué.

## Players and marks
world_side-players = Joueurs
world_side-player-seen = Dernière fois en jeu { $when }
world_side-more = Plus
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Montrer sur la carte
world_side-player-things = Objets
    .tip = Ce que le joueur porte, transporte et garde dans son coffre de l’Ender
world_side-player-less = Moins
world_side-player-mode = { $mode ->
        [0] Mode Survie
        [1] Mode Créatif
        [2] Mode Aventure
        [3] Mode Spectateur
       *[other] Mode de jeu inconnu
    }
world_side-player-played = Dans ce monde : { $time }
world_side-player-went = Distance : { $km } km à pied, à la nage, à cheval et en vol
world_side-player-mined = Blocs minés : { $n }, dont minerai de diamant : { $diamonds }
world_side-player-fights = Monstres vaincus : { $kills }, morts : { $deaths }
world_side-player-level = Niveau d'expérience : { $n }
world_side-marks = Repères

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Traces de joueurs
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Coffres ouverts : { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
    .text = Des coffres et tonneaux que quelqu'un a ouverts. Rien de précieux, mais un signe que des joueurs sont passés ici : le jeu pose les coffres fermés. L'élagage les garde tant que « Garder les coffres ouverts » est coché.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Blocs de { $x0 }, { $z0 } à { $x1 }, { $z1 }
world_side-chunk-none = Pas de chunk ici : le jeu ne l'a pas encore créé
world_side-chunk-later = Cet endroit est encore en cours de lecture
world_side-chunk-spawners = Générateurs de créatures : { $n }
world_side-chunk-opened = Coffre ou tonneau ouvert : une trace de joueurs
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Colorer la carte : « { $colors } »
world_side-chunk-copy = Copier les coordonnées
    .short = Copier
    .tip = Les coordonnées du milieu de ce chunk : x et z. Colle-les où tu veux ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Copié : { $x } { $z }

## Structures
world_side-structures = Structures

world_side-traders-chips = Choisis un métier : ses marchands apparaissent dans la liste et sur la carte
