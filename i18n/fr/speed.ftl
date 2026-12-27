# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Des mods de vitesse, une distance d'affichage à la portée de l'ordinateur et la mémoire pour le jeu.
speed-home = Le jeu rame ? Je te dis quels mods l'accélèrent et quoi changer.
    .button = Accélérer le jeu

## The screen
speed-title = Le jeu rame ?
speed-about = Ce qui aide le jeu à tourner plus vite : des mods de vitesse, ce qui le gêne, jusqu'où il affiche le monde et combien de mémoire il a.

speed-trouble = Ce qui gêne
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine et { $with } ne marchent pas ensemble : le jeu peut ne pas démarrer ou ramer encore plus. Mieux vaut garder { $with }.
    .button = Désactiver OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } et { $second } font la même chose et se gênent. Un seul suffit.
    .button = Désactiver { $second }
# $name: the shader pack.
speed-shaders = Les shaders « { $name } » sont activés. C'est joli, mais c'est le plus lourd pour la carte graphique. Si le jeu rame, essaie sans eux.
    .button = Désactiver les shaders

speed-mods = Mods de vitesse
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Seulement des mods connus.
       *[other] Seulement des mods connus, utilisés par des millions de joueurs.
    } Vérifié sur Modrinth : ils existent pour { $game }.
speed-asking = Je regarde sur Modrinth ce qu'il y a pour { $game }…
speed-no-loader = Les mods s'installent avec un chargeur de mods : Fabric, NeoForge ou un autre. Cette version du jeu n'en a pas.
speed-offline = Ça n'a pas marché : impossible de joindre Modrinth. Vérifie la connexion internet.
    .button = Réessayer
speed-all-set = Tout l'essentiel pour la vitesse est déjà là.
# $names: the mods for speed that are here.
speed-already = Déjà là : { $names }
speed-install = Installer
    .tip = Je le télécharge depuis Modrinth avec tout ce dont il a besoin. On peut l'enlever dans « { history-title } ».
speed-turn-on = Activer
    .tip = Il est déjà là, simplement désactivé. Je l'active.
# $n: how many mods.
speed-install-all = Tout installer : { $n }
    .tip = Je les télécharge depuis Modrinth avec tout ce dont ils ont besoin. Un bouton dans « { history-title } » remet tout comme avant.

# What each mod does.
speed-mod-sodium = Affiche le monde bien plus vite. Donne en général le plus d'images par seconde.
speed-mod-embeddium = Affiche le monde bien plus vite. C'est Sodium pour Forge et NeoForge.
speed-mod-lithium = Accélère le monde lui-même : créatures, mécanismes, physique. Rien ne change dans le jeu.
speed-mod-canary = Accélère le monde lui-même : créatures, mécanismes, physique. C'est Lithium pour Forge.
speed-mod-ferritecore = Le jeu a besoin de moins de mémoire.
speed-mod-modernfix = Le jeu démarre plus vite et prend moins de mémoire.
speed-mod-immediatelyfast = Affiche plus vite les textes, icônes et objets à l'écran et dans les menus.
speed-mod-entityculling = N'affiche pas les créatures et les coffres cachés derrière les murs.
speed-mod-moreculling = N'affiche pas les faces de blocs qu'on ne voit pas de toute façon, par exemple à l'intérieur des feuillages.
speed-mod-dynamicfps = Quand le jeu est réduit ou que tu es dans une autre fenêtre, il ne charge presque pas l'ordinateur.
speed-mod-badoptimizations = Supprime du travail inutile avec le ciel, la lumière et les cartes en main.
speed-mod-c2me = Crée et charge plus vite les nouvelles parties du monde.
speed-mod-scalablelux = Calcule la lumière plus vite, donc le monde charge plus vite.
speed-mod-slipstream = Affiche plus vite à l'écran du Mac les images déjà dessinées.
speed-mod-gla = Donne au jeu OpenGL 4.6 au lieu de l'ancien 4.1 d'Apple : les shaders complexes et des mods comme Voxy en ont besoin. Une partie de son code est fermée : son auteur ne la publie pas.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Distance d'affichage
# $render, $sim: chunks now.
speed-distance-now = Maintenant : affichage { $render } { $render ->
        [one] chunk
       *[other] chunks
    }, simulation { $sim } { $sim ->
        [one] chunk
       *[other] chunks
    }
speed-distance-about = La distance d'affichage, c'est jusqu'où tu vois le monde. La distance de simulation, c'est jusqu'où, autour de toi, le monde vit : les plantes poussent, les créatures bougent. Moins il y en a, plus c'est léger pour l'ordinateur.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = L'ordinateur a { $gb } Go de mémoire. Il tient un affichage de { $render } et une simulation de { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] L'affichage est déjà plus court, et Modivi ne l'augmente pas.
       *[sim] La simulation est déjà plus courte, et Modivi ne l'augmente pas.
    }
speed-distance-ok = Juste ce qu'il faut pour un ordinateur avec { $gb } Go de mémoire.
speed-distance-set = Mettre { $render } et { $sim }
    .tip = Le brouillard sera plus proche, et le jeu ira plus vite. On peut annuler dans « { history-title } ».
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Quand le jeu manque de mémoire, il se fige par à-coups ou plante : donne-lui-en alors plus. S'il en a assez, en ajouter ne le rendra pas plus rapide. { setup-memory-hint }
speed-no-file = Le jeu n'a pas encore son fichier d'options. Lance-le une fois, et on pourra changer la distance ici.
speed-next-start = Le jeu prendra les changements en compte à son prochain lancement. Chacun peut être annulé dans « { history-title } ».
