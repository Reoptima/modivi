# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Où des monstres peuvent apparaître
    .tip = Les endroits où le jeu peut faire apparaître un monstre : un sol adapté, deux blocs de hauteur et l'obscurité. La lumière est celle de la dernière sauvegarde du monde.
spawn_view-always = Toujours : il y fait sombre même le jour
spawn_view-night = Seulement la nuit et pendant l'orage
    .tip = En surface, c'est presque tout le terrain. Décoche-la : il restera les grottes et les coins sombres.
spawn_view-nether = Un monstre tient ici
spawn_view-end = Un enderman peut apparaître ici
spawn_view-nether-words = Dans le Nether, la lumière ne gêne presque pas. Les piglins zombifiés, les ghasts, les cubes de magma, les piglins et les hoglins apparaissent aussi près de la lave et des torches. Les squelettes, les wither squelettes et les endermen, seulement là où la lumière des blocs ne dépasse pas 7.
spawn_view-unknown-dim = Modivi ne connaît pas les règles de cette dimension : elle est montrée comme le monde normal.
spawn_view-peaceful = Dans ce monde, les monstres n'apparaissent pas en ce moment : difficulté Paisible. Les endroits où ils apparaîtraient sont marqués.
spawn_view-off = Dans ce monde, les monstres n'apparaissent pas en ce moment : les règles du jeu le disent. Les endroits où ils apparaîtraient sont marqués.
spawn_view-old = Un monde d'une ancienne version du jeu : les monstres y apparaissaient aussi sous une faible lumière des blocs, jusqu'à 7.
spawn_view-saved-minutes = { $n ->
        [0] Lumière comme à la sauvegarde du monde à l'instant
        [one] Lumière comme à la sauvegarde du monde il y a { $n } minute
       *[other] Lumière comme à la sauvegarde du monde il y a { $n } minutes
    }
spawn_view-saved-hours = { $n ->
        [one] Lumière comme à la sauvegarde du monde il y a { $n } heure
       *[other] Lumière comme à la sauvegarde du monde il y a { $n } heures
    }
spawn_view-saved-days = { $n ->
        [one] Lumière comme à la sauvegarde du monde il y a { $n } jour
       *[other] Lumière comme à la sauvegarde du monde il y a { $n } jours
    }
spawn_view-game-open = Le jeu est ouvert : il sauvegarde le monde toutes les 5 minutes.
    .server = Le serveur est démarré : il sauvegarde le monde toutes les 5 minutes.
spawn_view-unlit = { $n ->
        [one] La lumière n'est pas calculée dans { $n } [chunk](term-chunk) : rien n'y est marqué. Le jeu la calcule quand quelqu'un s'approche.
       *[other] La lumière n'est pas calculée dans { $n } [chunks](term-chunk) : rien n'y est marqué. Le jeu la calcule quand quelqu'un s'approche.
    }
spawn_view-why = [Pourquoi ce n'est pas marqué ici](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Monstres : toujours
spawn_view-here-night = Monstres : seulement la nuit
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Rapproche la carte pour voir le calque.
spawn_view-fair-cut = En fair-play, le calque n’apparaît que sans coupe : une coupe montrerait des grottes où les joueurs ne sont pas encore allés.
