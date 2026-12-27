# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Where monsters can spawn
    .tip = Places where the game can spawn a monster: a suitable floor, two blocks of height, and dark. The light is as the world was last saved.
spawn_view-always = Always: dark even by day
spawn_view-night = Only at night and in thunderstorms
    .tip = On the surface this is almost all the land. Untick it to see only caves and dark corners.
spawn_view-nether = A monster fits here
spawn_view-end = An enderman can spawn here
spawn_view-nether-words = In the Nether light hardly matters. Zombified piglins, ghasts, magma cubes, piglins and hoglins spawn next to lava and torches too. Skeletons, wither skeletons and endermen only where block light is 7 or less.
spawn_view-unknown-dim = Modivi does not know this dimension's rules: it is shown as in the Overworld.
spawn_view-peaceful = Monsters do not spawn in this world now: the difficulty is Peaceful. Marked where they would spawn.
spawn_view-off = Monsters do not spawn in this world now: the game rules say so. Marked where they would spawn.
spawn_view-old = A world from an old version of the game: there monsters also spawned in weak block light, up to 7.
spawn_view-saved-minutes = { $n ->
        [0] Light as the world was saved just now
        [one] Light as the world was saved { $n } minute ago
       *[other] Light as the world was saved { $n } minutes ago
    }
spawn_view-saved-hours = { $n ->
        [one] Light as the world was saved { $n } hour ago
       *[other] Light as the world was saved { $n } hours ago
    }
spawn_view-saved-days = { $n ->
        [one] Light as the world was saved { $n } day ago
       *[other] Light as the world was saved { $n } days ago
    }
spawn_view-game-open = The game is open: it saves the world every 5 minutes.
    .server = The server is running: it saves the world every 5 minutes.
spawn_view-unlit = { $n ->
        [one] Light is not worked out in { $n } [chunk](term-chunk): nothing is marked there. The game works it out when someone comes near.
       *[other] Light is not worked out in { $n } [chunks](term-chunk): nothing is marked there. The game works it out when someone comes near.
    }
spawn_view-why = [Why is this not marked](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Monsters: always
spawn_view-here-night = Monsters: only at night
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Zoom in on the map to see the layer.
spawn_view-fair-cut = In fair play the layer shows only without a cut: a cut would reveal caves players have not been to.
