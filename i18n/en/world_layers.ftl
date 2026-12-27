# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Map colors
world_layers-colors-blocks = Blocks
    .tip = The world from above, as seen from high up: grass, water, sand, snow.
world_layers-colors-time = Where players were
    .tip = The warmer the color, the longer players were here. Gray places: nobody stayed there.
world_layers-colors-age = When players were last here
    .tip = Only the places where players were: light ones lately, dark ones long ago (by the day the game last saved the place). Where nobody stayed: gray.
world_layers-colors-size = Disk space
    .tip = How much disk space each chunk takes. The brightest are the heaviest.
world_layers-colors-edges = Unfinished edges
    .tip = The orange chunks are ones the game only began to make, at the edge of the world where someone went by. They can go without losing anything: the game finishes them when someone comes.
world_layers-colors-biome = Biomes
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = On the map
world_layers-layer-marks = Players
world_layers-layer-more-marks = Beds, deaths and waypoints
world_layers-layer-opened = Opened chests
    .tip = Chests and barrels players opened and emptied: signs that they were here. The number on the right: in how many chunks there are some.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Only the ones at height Y { $y } show
world_layers-layer-deep = Underground structures
    .tip = Mineshafts, ancient cities, strongholds and other structures under the land, dashed. When the map is cut, only the structures at its height show, with or without this.
world_layers-layer-spawners = Monster spawners
    .tip = Dark cages: places where monsters appear. Seen when the map is zoomed in.
world_layers-layer-finds = { world-finds }
world_layers-more = More
    .tip = Less often needed: opened chests, underground structures, monster spawners.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Hidden in fair play
# The game's keys, as switches under «Ещё».
world_layers-f3 = Details by the pointer (F3)
    .tip = Like the game's debug screen (F3): the block's coordinates, the chunk, the region file and the biome by the pointer.
world_layers-borders = Chunk borders (F3+G)
    .tip = Like F3+G in the game: the chunks' grid and the regions' frames at any zoom.
world_layers-in-chunks = The number on the right: in how many chunks there are some.
world_layers-closer = Zoom in to see them
world_layers-legend-little = A little
world_layers-legend-much = A long time
world_layers-legend-nobody = Nobody stayed here
world_layers-age-nobody = Nobody has stayed anywhere here yet.
world_layers-legend-edge = Unfinished chunks
world_layers-recent =
    { $days ->
        [7] Only where someone was in the last week
        [30] Only where someone was in the last month
        [90] Only where someone was in the last 3 months
        [180] Only where someone was in the last half year
        [365] Only where someone was in the last year
       *[all] Everywhere someone has been
    }
    .tip = Slide it left to see only the places visited lately. The rest turns gray.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_layers-biome-more = And { $n } more { $n ->
        [one] biome
       *[other] biomes
    }
world_layers-biome-less = Show fewer
world_layers-picture = Save the map as a picture (F2)
    .tip = The whole map of this dimension, in the colors chosen now, as a picture in “Downloads”.
world_layers-picture-saving = Saving the picture…
world_layers-picture-saved = The picture is in “Downloads”: { $file }
world_layers-picture-none = Nothing to save here yet.
world_layers-picture-failed = The picture could not be saved: { $error }
world_layers-bare = Hide everything over the map (F1)
    .tip = Like F1 in the game: everything over the map hides and only the map stays. To bring it back: F1, Esc or the button in the map's corner.

## Under the pointer
world_layers-spawner = Monster spawner, height { $y }
world_layers-group = { $name } and { $n } more { $n ->
        [one] structure
       *[other] structures
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Others: { $n }
world_layers-group-zoom = Click to zoom in: each will get its own badge

world_layers-layer-traders = { world_things-group-traders }
    .tip = Villagers who trade, and wandering traders. Click a badge to see the trades.
world_layers-layer-pets = Named mobs and pets
    .tip = Mobs with a name tag, and tamed ones
