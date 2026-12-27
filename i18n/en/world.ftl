# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Reading the world…
world-reading-n = Reading the world: { $done } of { $all }
world-head-land = The world's land takes { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = A server's world, for looking only. Its land takes { $size }
world-open-folder = Open the world's folder
world-tab-map = Map
# The tab's tip in a server's world.
world-map-about = The map of the world from above and in 3D: structures, players, their beds and the spawn point.
world-tab-advancements = Advancements
world-advancements-about = What has been achieved in this world and what is left: in the game itself and in mods, for every player.
world-tab-trim = Trim
world-tab-copies = Copies
world-copies-about = From a copy the world can be put back as it was. Copies made in the game itself or by backup mods are shown here too.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Overworld
world-dim-nether = Nether
world-dim-end = The End

## The map's side: colours and height
world-legend-today = today

## Players and marks
world-player-unknown = Player without a name
world-mark-player = { $name }
world-mark-respawn = Bed or respawn anchor: { $name }
world-mark-death = Last death: { $name }
world-mark-spawn = The world's spawn point
world-mark-waypoint = Waypoint “{ $name }”
world-mark-xaero-death = Xaero's waypoint: place of death

## What does not appear in a world by itself
world-finds = Worth keeping
    .text = Things that never appear in a world by themselves. Chests and blocks the game itself puts in structures don't count: they come back. Trimming leaves such places alone.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = beacon
    .line = Beacon
world-find-diamond = block of diamond
    .line = Block of diamond
world-find-netherite = block of netherite
    .line = Block of netherite
world-find-shulker = shulker box
    .line = Shulker box
world-find-items = chest or barrel with things in it
    .line = Chest or barrel with things in it
world-find-portal = Nether portal
    .line = Nether portal
world-find-opened = opened chest or barrel
    .line = Opened chest or barrel

## Under the pointer
world-here-nobody = No players were here
world-here-time = Players were here { $time }
world-here-unreadable = This chunk could not be read: it is left alone
world-here-saved = Last here { $when }
world-here-size = The chunk takes { $size }
world-here-size-big = The chunk takes more than 1 MB: it lies in a .mcc file of its own
world-here-edge = An unfinished chunk: the game only began to make it
world-minutes = { $n } min
world-hours = { $n } h

## Structures
world-structure = { $kind ->
        [village] Village
        [mineshaft] Mineshaft
        [stronghold] Stronghold
        [fortress] Nether Fortress
        [bastion] Bastion Remnant
        [end_city] End City
        [mansion] Woodland Mansion
        [monument] Ocean Monument
        [temple] Temple
        [hut] Swamp Hut
        [igloo] Igloo
        [shipwreck] Shipwreck
        [ruins] Ocean Ruins
        [trail_ruins] Trail Ruins
        [outpost] Pillager Outpost
        [ancient_city] Ancient City
        [trial_chambers] Trial Chambers
        [portal] Ruined Portal
        [treasure] Buried Treasure
        [fossil] Nether Fossil
        [camp] Abandoned Camp
       *[other] Structure
    }
world-structure-mod = { $name } ({ $mod_name })
