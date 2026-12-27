# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Lecture du monde…
world-reading-n = Lecture du monde : { $done } sur { $all }
world-head-land = Le terrain du monde occupe { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Monde d'un serveur, à regarder seulement. Son terrain occupe { $size }
world-open-folder = Ouvrir le dossier du monde
world-tab-map = Carte
# The tab's tip in a server's world.
world-map-about = La carte du monde vue du dessus et en 3D : structures, joueurs, leurs lits et le point d'apparition.
world-tab-advancements = Progrès
world-advancements-about = Ce qui est déjà accompli dans ce monde et ce qui reste : dans le jeu lui-même et dans les mods, pour chaque joueur.
world-tab-trim = Élaguer
world-tab-copies = Copies
world-copies-about = À partir d'une copie, le monde peut redevenir comme il était. Les copies faites dans le jeu lui-même ou par des mods de sauvegarde sont visibles ici aussi.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Surface
world-dim-nether = Nether
world-dim-end = L'End

## The map's side: colours and height
world-legend-today = aujourd'hui

## Players and marks
world-player-unknown = Joueur sans nom
world-mark-player = { $name }
world-mark-respawn = Lit ou ancre de réapparition : { $name }
world-mark-death = Dernière mort : { $name }
world-mark-spawn = Point d'apparition du monde
world-mark-waypoint = Repère « { $name } »
world-mark-xaero-death = Repère de Xaero : lieu de mort

## What does not appear in a world by itself
world-finds = Précieux
    .text = Des choses qui n'apparaissent jamais seules dans un monde. Les coffres et blocs que le jeu place lui-même dans les structures ne comptent pas : ils reviennent. L'élagage ne touche pas à ces endroits.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = balise
    .line = Balise
world-find-diamond = bloc de diamant
    .line = Bloc de diamant
world-find-netherite = bloc de netherite
    .line = Bloc de netherite
world-find-shulker = boîte de Shulker
    .line = Boîte de Shulker
world-find-items = coffre ou tonneau avec des objets dedans
    .line = Coffre ou tonneau avec des objets dedans
world-find-portal = portail du Nether
    .line = Portail du Nether
world-find-opened = coffre ou tonneau ouvert
    .line = Coffre ou tonneau ouvert

## Under the pointer
world-here-nobody = Aucun joueur n'est venu ici
world-here-time = Les joueurs sont restés ici { $time }
world-here-unreadable = Ce chunk n'a pas pu être lu : on n'y touche pas
world-here-saved = Dernière fois : { $when }
world-here-size = Le chunk prend { $size }
world-here-size-big = Le chunk prend plus de 1 Mo : il est dans son propre fichier .mcc
world-here-edge = Un chunk inachevé : le jeu a seulement commencé à le créer
world-minutes = { $n } min
world-hours = { $n } h

## Structures
world-structure = { $kind ->
        [village] Village
        [mineshaft] Puits de mine
        [stronghold] Fort
        [fortress] Forteresse du Nether
        [bastion] Vestiges de bastion
        [end_city] Cité de l'End
        [mansion] Manoir des bois
        [monument] Monument océanique
        [temple] Temple
        [hut] Cabane des marais
        [igloo] Igloo
        [shipwreck] Épave
        [ruins] Ruines sous-marines
        [trail_ruins] Ruines de sentier
        [outpost] Avant-poste de pillards
        [ancient_city] Ancienne cité
        [trial_chambers] Chambres des épreuves
        [portal] Portail en ruine
        [treasure] Trésor enfoui
        [fossil] Fossile du Nether
        [camp] Camp abandonné
       *[other] Structure
    }
world-structure-mod = { $name } ({ $mod_name })
