# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = This world has no land yet: nobody has played in it.

## Players and marks
world_side-players = Players
world_side-player-seen = Last in the game { $when }
world_side-more = More
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Show on the map
world_side-player-things = Items
    .tip = What the player wears and carries, and what is in their ender chest
world_side-player-less = Less
world_side-player-mode = { $mode ->
        [0] Survival Mode
        [1] Creative Mode
        [2] Adventure Mode
        [3] Spectator Mode
       *[other] Game mode not known
    }
world_side-player-played = In this world: { $time }
world_side-player-went = Distance: { $km } km on foot, swimming, riding and flying
world_side-player-mined = Blocks mined: { $n }, diamond ore among them: { $diamonds }
world_side-player-fights = Mobs beaten: { $kills }, deaths: { $deaths }
world_side-player-level = Experience level: { $n }
world_side-marks = Marks

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Signs of players
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Opened chests: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
    .text = Chests and barrels someone opened. Nothing valuable, just a sign that players were here: the game places chests closed. Trimming keeps them while “{ world_trim-opened }” is ticked.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Blocks from { $x0 }, { $z0 } to { $x1 }, { $z1 }
world_side-chunk-none = No chunk here: the game has not made it yet
world_side-chunk-later = This place is still being read
world_side-chunk-spawners = Monster spawners: { $n }
world_side-chunk-opened = Opened chest or barrel — a sign players were here
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Color the map: “{ $colors }”
world_side-chunk-copy = Copy coordinates
    .short = Copy
    .tip = The coordinates of this chunk's middle: x and z. Paste them anywhere ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Copied: { $x } { $z }

## Structures
world_side-structures = Structures

world_side-traders-chips = Choose a profession: its traders are listed and shown on the map
