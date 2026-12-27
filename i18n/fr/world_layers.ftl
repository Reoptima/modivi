# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Couleurs de la carte
world_layers-colors-blocks = Blocs
    .tip = Le monde vu d'en haut : herbe, eau, sable, neige.
world_layers-colors-time = Où les joueurs sont allés
    .tip = Plus la couleur est chaude, plus les joueurs sont restés longtemps. Les endroits gris : personne ne s'y est arrêté.
world_layers-colors-age = Quand des joueurs sont venus la dernière fois
    .tip = Seulement les endroits où des joueurs sont venus : clairs récemment, sombres il y a longtemps (d'après le jour où le jeu a enregistré l'endroit pour la dernière fois). Là où personne ne s'est arrêté : en gris.
world_layers-colors-size = Espace disque
    .tip = La place sur le disque que prend chaque chunk. Les plus vifs sont les plus lourds.
world_layers-colors-edges = Bords inachevés
    .tip = Les chunks orange sont ceux que le jeu a seulement commencé à créer, au bord du monde où quelqu'un est passé. On peut les enlever sans rien perdre : le jeu les termine quand quelqu'un vient.
world_layers-colors-biome = Biomes
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = Sur la carte
world_layers-layer-marks = Joueurs
world_layers-layer-more-marks = Lits, morts et repères
world_layers-layer-opened = Coffres ouverts
    .tip = Coffres et tonneaux que les joueurs ont ouverts et vidés : des traces de leur passage. Le nombre à droite : dans combien de chunks il y en a.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Seules celles à la hauteur Y { $y } s'affichent
world_layers-layer-deep = Structures souterraines
    .tip = Puits de mine, anciennes cités, forts et autres structures sous terre, en pointillés. Quand la carte est coupée, seules les structures à sa hauteur s'affichent, avec ou sans cette case.
world_layers-layer-spawners = Générateurs de créatures
    .tip = Cages sombres : là où apparaissent des créatures. Visibles quand la carte est rapprochée.
world_layers-layer-finds = { world-finds }
world_layers-more = Plus
    .tip = Moins souvent utile : coffres ouverts, structures souterraines, générateurs de créatures.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Caché en fair-play
# The game's keys, as switches under «Ещё».
world_layers-f3 = Détails près du pointeur (F3)
    .tip = Comme l'écran de débogage du jeu (F3) : coordonnées du bloc, chunk, fichier de région et biome près du pointeur.
world_layers-borders = Bordures des chunks (F3+G)
    .tip = Comme F3+G dans le jeu : la grille des chunks et les cadres des régions à tout zoom.
world_layers-in-chunks = Le nombre à droite : dans combien de chunks il y en a.
world_layers-closer = Rapproche la carte pour les voir
world_layers-legend-little = Peu
world_layers-legend-much = Longtemps
world_layers-legend-nobody = Personne ne s'est arrêté ici
world_layers-age-nobody = Personne ne s'est encore arrêté ici.
world_layers-legend-edge = Chunks inachevés
world_layers-recent =
    { $days ->
        [7] Seulement les endroits visités cette dernière semaine
        [30] Seulement les endroits visités ce dernier mois
        [90] Seulement les endroits visités ces 3 derniers mois
        [180] Seulement les endroits visités ces six derniers mois
        [365] Seulement les endroits visités cette dernière année
       *[all] Tous les endroits où quelqu'un est venu
    }
    .tip = Glisse vers la gauche pour ne voir que les endroits récents. Le reste devient gris.
world_layers-biome-line = { $name } : { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_layers-biome-more = Et { $n } { $n ->
        [one] autre biome
       *[other] autres biomes
    }
world_layers-biome-less = Afficher moins
world_layers-picture = Enregistrer la carte en image (F2)
    .tip = Toute la carte de cette dimension, dans les couleurs choisies maintenant, en image dans « Téléchargements ».
world_layers-picture-saving = Enregistrement de l'image…
world_layers-picture-saved = L'image est dans « Téléchargements » : { $file }
world_layers-picture-none = Rien à enregistrer ici pour l'instant.
world_layers-picture-failed = L'image n'a pas pu être enregistrée : { $error }
world_layers-bare = Masquer tout ce qui est sur la carte (F1)
    .tip = Comme F1 dans le jeu : tout ce qui est sur la carte se cache, il ne reste que la carte. Pour revenir : F1, Échap ou le bouton dans le coin de la carte.

## Under the pointer
world_layers-spawner = Générateur de créatures, hauteur { $y }
world_layers-group = { $name } et { $n } { $n ->
        [one] autre structure
       *[other] autres structures
    }
world_layers-group-kind = { $name } : { $n }
world_layers-group-other = Autres : { $n }
world_layers-group-zoom = Clique pour rapprocher la carte : chacune aura sa propre icône

world_layers-layer-traders = { world_things-group-traders }
    .tip = Les villageois qui font du commerce et les marchands ambulants. Clique sur une icône pour voir les échanges.
world_layers-layer-pets = Créatures nommées et animaux apprivoisés
    .tip = Créatures avec une étiquette et apprivoisées
