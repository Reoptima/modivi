# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Fais glisser la carte avec la souris, la molette la rapproche ou l'éloigne. Clique sur un endroit pour voir ce qu'il y a.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] bloc
       *[other] blocs
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Calques
    .tip = Les couleurs de la carte et ce qu'elle montre
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Fair-play
    .on = La carte comme en survie : le terrain que les joueurs ont pu voir et les structures dont ils se sont approchés. Le reste est sous le brouillard ; pas de souterrain ni de générateurs, et une coupe seulement dans le Nether. Clique pour tout afficher.
    .off = Afficher la carte comme en survie : du brouillard là où les joueurs n'ont pas pu voir, sans souterrain, sans générateurs ni structures dont ils ne se sont jamais approchés.
# Under the pointer, over land in fair play's fog.
world_map-fog = Dans le brouillard : les joueurs n'ont jamais vu aussi loin
world_map-bare-back = Tout remettre sur la carte (F1 ou Échap)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Boutons de déplacement
    .tip = Flèches, rotation, monter et descendre, plus près et plus loin en boutons, pour qui a du mal avec la souris ou le clavier. La souris et les touches marchent aussi sans eux.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Aide
    .tip = Afficher ou masquer l'aide en bas
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listes
    .tip = Joueurs, repères, structures, ce qui est précieux et traces de joueurs
# For a screen reader: the map's name, and what is said after it.
world_map-map = Carte du monde
    .tip = Les flèches déplacent la carte, plus et moins la rapprochent et l'éloignent, Début va au joueur, M ouvre la vue en 3D. Tout ce qui est sur la carte est aussi dans « { world_map-lists } ».
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = Ce monde n'a pas de terrain enregistré : la carte n'a rien à montrer.
    .old = Le terrain de ce monde est enregistré au format des très anciennes versions du jeu (avant 1.2) : Modivi ne sait pas le dessiner.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Aller au joueur (Début)
    .none = Aucun joueur dans cette dimension
world_map-whole = Le monde entier
world_map-nearer = Plus près (+)
world_map-farther = Plus loin (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Déplacer la carte vers la gauche (flèche gauche)
world_map-up = Déplacer la carte vers le haut (flèche haut)
world_map-down = Déplacer la carte vers le bas (flèche bas)
world_map-right = Déplacer la carte vers la droite (flèche droite)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Hauteur
world_map-height-top = Surface
    .tip = Le terrain vu d'en haut, comme depuis le ciel.
world_map-height-whole = Entier
    .tip = Tout le Nether, sans coupe.
world_map-height-slice = Coupe
    .tip = Montre ce qui est sous cette hauteur, comme la minicarte de Xaero dans les grottes.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Vue en 3D (M) : la zone autour du chunk choisi (essai)
    .back = Retour à la carte (M ou Échap)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Partie du monde en 3D
    .tip = Les flèches et W A S D la déplacent, Q et E la tournent, R et F l'inclinent, plus et moins la rapprochent ou l'éloignent, C fait voir de plus près, M ou Échap revient à la carte.
# Along the view's bottom.
world_map-3d-hint = Fais glisser pour la déplacer, avec le bouton droit pour la tourner ; la molette la rapproche ou l'éloigne. C pour voir de plus près, M pour revenir à la carte.
world_map-3d-making = Construction de la zone…
world_map-3d-empty = Pas de terrain enregistré ici : rien à montrer.
world_map-3d-unsupported = La carte graphique de cet ordinateur ne peut pas afficher la vue en 3D.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Montrer une zone de { $n } × { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Tourner à gauche (Q)
world_map-3d-right = Tourner à droite (E)
world_map-3d-up = Voir d'en haut (R)
world_map-3d-down = Voir de côté (F)
world_map-3d-move-left = Aller à gauche (flèche gauche ou A)
world_map-3d-move-ahead = Avancer (flèche haut ou W)
world_map-3d-move-back = Reculer (flèche bas ou S)
world_map-3d-move-right = Aller à droite (flèche droite ou D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Distance
    .tip = Le terrain autour se voit à environ { $n } { $n ->
        [one] bloc
       *[other] blocs
    } de chaque côté. Plus c'est proche, plus c'est léger pour la carte graphique.
world_map-3d-reach-near = Proche
world_map-3d-reach-middle = Moyenne
world_map-3d-reach-far = Loin
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Orbite
    .tip = La caméra tourne autour du point qu'elle regarde
world_map-3d-fly = Voler
    .tip = Vole toi-même, comme un spectateur dans le jeu : W A S D, Espace pour monter, Maj pour descendre
# A tick while flying: off, one walks.
world_map-3d-through = À travers les blocs
    .tip = Décoche (ou appuie sur N) pour voler comme en Créatif : les murs t'arrêtent, Espace deux fois pour te poser ou décoller.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Vue 3D
    .tip = Le ciel et le moment de la journée, les beaux graphismes, ce qui est affiché et la qualité.
world_map-3d-sky = Ciel
world_map-3d-show = Afficher
world_map-3d-quality = Qualité
world_map-3d-own = Personnalisée
world_map-3d-parts = Zone et distance
world_map-3d-light-fancy = Avec les beaux graphismes, la lumière est toujours activée.
world_map-3d-hour-strip = Fais glisser le soleil : le moment de la journée. Les flèches avancent d'un quart d'heure.
world_map-3d-saving = Économe
    .tip = Moins de mémoire et de travail pour la carte graphique : une zone de 8 × 8, seulement le terrain proche.
world_map-3d-usual = Normale
    .tip = Une zone de 16 × 16, tout le terrain lointain, sa partie proche en blocs.
world_map-3d-full = Complète
    .tip = Comme « Normale », et le terrain en blocs se voit beaucoup plus loin.
world_map-3d-size = Zone
world_map-3d-fine = Terrain lointain
    .tip = De vrais blocs avec textures et arbres jusqu'à { $n } blocs autour (0 : couleur et hauteur seules)
world_map-3d-fine-plain = Simple
world_map-3d-fine-blocks = En blocs
world_map-3d-fine-all = En blocs, plus loin
world_map-3d-things = Créatures et objets
    .tip = Animaux, monstres, villageois, porte-armures, cadres, tableaux et objets au sol, là où le jeu les a enregistrés.
world_map-3d-roof = Plafond du Nether
    .tip = La couche de bedrock au-dessus de tout le Nether et ce qui se trouve dessus. Sans le plafond, tu vois d'en haut les grottes en dessous.
world_map-3d-thing-baby = Bébé
world_map-3d-thing-tame = Apprivoisé
world_map-3d-thing-health = Santé : { $n }
world_map-3d-thing-wears = Porte : { $list }
world_map-3d-thing-inside = À l'intérieur : { $list }
world_map-3d-hour = Moment de la journée
    .tip = Seulement dans cette vue : rien ne change dans le monde.
world_map-3d-hour-plain = Toujours clair
world_map-3d-hour-world = Comme dans le monde
world_map-3d-hour-dawn = Lever du soleil
world_map-3d-hour-noon = Jour
world_map-3d-hour-dusk = Coucher du soleil
world_map-3d-hour-night = Nuit
world_map-3d-fancy = Beaux graphismes
    .tip = Ombres du soleil, lumière douce, vagues et reflets, nuages, météo. La carte graphique travaille beaucoup plus et Modivi prend plus de mémoire.
world_map-3d-fancy-none = La carte graphique de cet ordinateur ne peut pas afficher les beaux graphismes.
world_map-3d-weather-clear = Dégagé
world_map-3d-weather-cloudy = Nuageux
world_map-3d-weather-rain = Pluie
world_map-3d-weather-snow = Neige
world_map-3d-shoot = Image de la vue sans les boutons, dans Téléchargements (F2)
world_map-3d-light = Lumière comme dans le jeu
    .tip = Les torches, la lave et les fenêtres éclairent comme enregistré dans le monde. Les grottes ne sont jamais complètement noires.
world_map-3d-moving = L'eau, le feu, les feuilles et l'herbe bougent
    .tip = Tant que c'est activé, la carte graphique travaille en permanence.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Clique pour voir ce qu'il y a dedans
world_map-3d-chest-right = Clic droit pour voir ce qu'il y a dedans
world_map-3d-chest-player-click = Clique pour voir ce que le joueur a sur lui
world_map-3d-chest-player-right = Clic droit pour voir ce que le joueur a sur lui
world_map-3d-chest-none = Il n'y a rien à ouvrir ici.
world_map-3d-chest-player = Joueur
world_map-3d-chest-worn = Porté
world_map-3d-chest-hand = Main secondaire
world_map-3d-chest-carried = Inventaire
world_map-3d-chest-ender = Coffre de l'Ender
world_map-3d-chest-ender-of = Coffre de l'Ender : { $who }
world_map-3d-chest-more = Mains et le reste
world_map-3d-chest-taken = { $n } sur { $all } occupés
world_map-3d-chest-hint = De petits carrés dans le coin : il y a quelque chose dedans. Clique pour l'ouvrir ; Échap pour revenir.
world_map-3d-chest-free = { $name } : vide
world_map-3d-chest-look = { $name } (apparence)
world_map-3d-chest-place = { $place ->
    [head] Tête
    [chest] Corps
    [legs] Jambes
    [feet] Pieds
   *[hand] Main secondaire
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Durabilité : { $left } sur { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] bloc
       *[other] blocs
    }
world_map-3d-north = Se tourner vers le nord
world_map-3d-surface = À la surface
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, vers { $way ->
        [north] le nord
        [east] l'est
        [south] le sud
       *[west] l'ouest
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, vers { $way ->
        [north] le nord
        [east] l'est
        [south] le sud
       *[west] l'ouest
    }, { $speed } { $speed ->
        [one] bloc
       *[other] blocs
    } par seconde
# Buttons while flying.
world_map-3d-rise = Monter (Espace)
world_map-3d-sink = Descendre (Maj)
world_map-3d-faster = Plus vite (plus ou la molette)
world_map-3d-slower = Moins vite (moins ou la molette)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Clique sur la vue pour regarder avec la souris, Échap la libère. W A S D pour voler, Espace et Maj pour monter et descendre, Ctrl pour aller plus vite, la molette règle la vitesse, C pour voir de plus près, M pour revenir à la carte. { $mode ->
        [through] N pour voler entre les blocs, comme en Créatif.
       *[soars] Espace deux fois pour marcher, N pour traverser les blocs.
    }
world_map-3d-walk-hint = Clique sur la vue pour regarder avec la souris, Échap la libère. W A S D pour marcher, Espace pour sauter, Ctrl pour courir, Maj pour t'accroupir, C pour voir de plus près, M pour revenir à la carte. Espace deux fois pour voler, N pour traverser les blocs.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Mûr
world_map-3d-grown = Poussé à { $n } %
world_map-3d-power = Signal : { $n } sur 15
world_map-3d-honey = Miel : { $n } sur { $all }
world_map-3d-zoom = Voir de plus près (maintiens C, molette pour plus)
world_map-3d-gate-none = Personne n'est encore allé là où mène ce portail : { $place }.
world_map-3d-gate-click = Clique pour passer le portail
world_map-3d-gate-right = Entre en volant ou clique droit pour passer le portail
world_map-3d-live = Le monde est ouvert dans le jeu : la vue se met à jour quand le jeu enregistre.
    .server = Le serveur est démarré : la vue se met à jour quand il enregistre le monde.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } réapparaît ici
world_map-3d-respawn-someone = Le point de réapparition de quelqu'un (nom inconnu)
world_map-3d-loot = Personne ne l'a encore ouvert : le jeu y met le butin à l'ouverture.
world_map-3d-empty-inside = Vide à l'intérieur
world_map-3d-more = …et { $n } de plus
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    }, { $faces } { $faces ->
        [one] face
       *[other] faces
    }, { $pictures } { $pictures ->
        [one] texture
       *[other] textures
    }, { $size } sur la carte graphique, construit en { $ms } ms

world_map-3d-trader-right = Clic droit pour voir les échanges
