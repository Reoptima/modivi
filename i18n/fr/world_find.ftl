# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Chercher : objet, créature, structure, x z
# Over the list while nothing is typed.
world_find-tip = Écris ce qu'il faut trouver, ou un lieu : 120 −340
world_find-none = Rien trouvé
    .text = Essaie un autre mot ou un lieu : 120 −340
world_find-reading = Le monde est encore en lecture : il y en aura plus
# The first line when a place is typed.
world_find-go = Aller à x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] chunk
       *[other] chunks
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Blocs
world_find-blocks-all = dans tout le monde
world_find-blocks-twin = Avec « { $name } »
world_find-blocks-tip = Chercher un bloc dans tout le monde : Modivi lit tous les chunks de cette dimension que le jeu a déjà créés et montre sur la carte où il se trouve.
world_find-blocks-more = Encore { $n } : tape un mot plus précis
world_find-blocks-fair = En fair-play, les blocs ne sont pas cherchés dans tout le monde
    .tip = Le fair-play ne montre que ce que les joueurs ont pu voir eux-mêmes. On le désactive avec le bouton « Fair-play » de la carte.

world_find-blocks-stop = { common-stop }
    .tip = Ce qui a été trouvé reste sur la carte
world_find-blocks-tick = Sélectionner pour chercher avec d'autres ({ $keys })
world_find-blocks-hint = – coche des cases ({ $keys }) pour en chercher plusieurs d'un coup
world_find-blocks-find = Chercher la sélection ({ $n })
    .tip = Chercher les blocs sélectionnés dans tout le monde : les endroits de tous en une seule liste, du plus proche au plus loin
world_find-blocks-most = Pas plus de { $n } à la fois
world_find-said-block = { $name }, { $on ->
        [yes] coché
       *[other] pas coché
    }. Sélectionnés : { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Affichés : { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Lieu le plus proche
        [place] Lieu le plus proche
        [spawner] Le plus proche
       *[other] La plus proche
    }
    .tip = { $player ->
        [yes] Le plus près du joueur
       *[other] Le plus près du centre de la carte
    }
world_find-back = Endroit précédent
    .tip = { $player ->
        [yes] Un peu plus près du joueur
       *[other] Un peu plus près
    }
world_find-next = Endroit suivant
    .tip = { $player ->
        [yes] Un peu plus loin du joueur
       *[other] Un peu plus loin
    }
world_find-at = { $k } sur { $n }
world_find-said = { $what } – { $k } sur { $n }
world_find-round = C'était le plus loin, de nouveau le plus proche
    .back = C'était le plus proche, maintenant le plus loin
world_find-off = Ne plus afficher

## Structures: their sections by where they come from, their variants
world_find-source-game = Structures du jeu
# $name: a datapack's name (its folder or file).
world_find-source-pack = Pack de données « { $name } »
world_find-source-unknown = Mod ou pack de données introuvable
    .tip = Ces structures sont restées dans le monde d'un mod ou pack de données qui n'est plus dans le dossier du jeu.
# On hovering a structure whose name is made from its id.
world_find-from-id = Le mod ne donne pas de nom à cette structure : il vient de son nom dans les fichiers.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Normale
world_find-variant-n = Variante { $n }
world_find-variant-mountain = Montagnes
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Été
        [winter] Hiver
        [autumn] Automne
       *[spring] Printemps
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind } : { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Clique sur une : je les montre toutes sur la carte

world_find-things-reading = Lecture des coffres du monde : { $n } %
world_find-things-full = Ce monde contient énormément d'objets : ils ne sont pas tous ici
world_find-sells = Vendu : { $name }
world_find-buys = Acheté : { $name }
world_find-from = { $many ->
        [one] pour { $n } { $n ->
            [one] émeraude
           *[other] émeraudes
        }
       *[other] dès { $n } { $n ->
            [one] émeraude
           *[other] émeraudes
        }
    }
world_find-xyz = x { $x }, z { $z }, hauteur { $y }
world_find-away = à { $n } { $n ->
        [one] bloc
       *[other] blocs
    }
world_find-spot-n = { $n } · { $at }
world_find-spot-price = { $n } { $n ->
        [one] émeraude
       *[other] émeraudes
    } · { $at }
world_find-then-mobs = Ensuite, ce que portent les créatures, de la plus proche à la plus lointaine
world_find-more-places = { $n ->
        [one] Encore { $n } endroit
       *[other] Encore { $n } endroits
    }
world_find-more-kinds = Et { $n } de plus : précise le mot
world_find-ahead = Regarder à l'avance
    .tip = Ce que vendront les prochains villageois, calculé d'après la graine du monde
world_find-ahead-line = { $work }, { $level }, n° { $n } · { $price }

world_find-hidden = Encore { $n } – dans d'autres mods
world_find-show-all = Tout montrer
world_find-at-tip = Tape @ et le nom d'un mod pour chercher seulement dedans
world_find-funnel = { suggest-title }
world_find-funnel-of = Chercher seulement dans un mod : { $name }
world_find-ticks = Chercher seulement dans des mods
    .text = Le nombre : ce qu'on trouverait dans le mod
world_find-only-mods = Seulement du mod :
world_find-without-mods = Sans le mod :
world_find-unfilter = Enlever le filtre
world_find-unfilter-one = Enlever le filtre : { $name }
world_find-no-mod = Il n'y a pas de mod « { $name } » dans ce monde
world_find-mod-empty = Rien dans ce monde ne vient du mod « { $name } »
