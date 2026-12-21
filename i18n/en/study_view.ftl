study_view-name = Inspect
    .tip = A ruler and a frame: how many blocks lie between two places, what is inside the frame, where the ore is and what grows.
study_view-done = Done
    .tip = Close the ruler and the frame (Esc)
study_view-ruler = Ruler
study_view-frame = Frame
study_view-hint = { $mode ->
        [fly] Aim the crosshair at a block and click or press Enter:
       *[orbit] Click a block, or point at it and press Enter:
    } { $what ->
        [ruler] { $step ->
            [second] that is the ruler's second point.
           *[first] that is the ruler's first point.
        }
       *[frame] { $step ->
            [second] that is the frame's second corner.
           *[first] that is the frame's first corner.
        }
    } { $mode ->
        [fly] Esc frees the mouse, Esc again closes.
       *[orbit] Esc closes.
    }

study_view-said-point = Point: x { $x }, y { $y }, z { $z }
study_view-said-frame = Frame { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole }.{ $tenth }
    }
study_view-point = Point { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Click two blocks and the ruler shows how far apart they are.
study_view-diff = Difference
study_view-with-ends = Blocks, both ends
study_view-along-x = Along x (east–west)
study_view-along-y = Along y (height)
study_view-along-z = Along z (south–north)
study_view-straight = Straight: { $tenth ->
        [0] { $whole } { $whole ->
            [one] block
           *[other] blocks
        }
       *[other] { $whole }.{ $tenth } blocks
    }
study_view-copy-points = Coordinates
    .tip = Copy the coordinates of both points
study_view-go-second = Go to the second point
    .tip = The 3D view moves to the second point.
study_view-reset = Reset
study_view-copied = Copied

study_view-frame-hint = Click two blocks: they are the frame's corners. Everything inside is counted, the solid rock too.
study_view-frame-second = Now click the second corner.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] cell
       *[other] cells
    }
study_view-sides = Sides
    .tip = Move each side of the frame by an exact number of blocks
study_view-new = New frame
    .tip = Remove this frame and set another
study_view-edge = The frame cannot go further: the loaded blocks end there. Move the view or choose a bigger area in “{ world_map-3d-looks }”.
study_view-reading = Counting what is inside…
study_view-west = West
study_view-east = East
study_view-bottom = Bottom
study_view-top = Top
study_view-north = North
study_view-south = South
study_view-less = { $side }: one block less
study_view-more = { $side }: one block more
study_view-handle = { $side }: drag to move this side of the frame

study_view-tab-blocks = Blocks · { $n }
study_view-tab-things = Items · { $n }
study_view-tab-ore = Ore · { $n }
study_view-tab-farm = Farm

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] stack
           *[other] stacks
        }
       *[other] { $stacks } { $stacks ->
            [one] stack
           *[other] stacks
        } and { $rest }
    }
study_view-copy-list = Copy as a list
    .tip = Copy the list to paste it into notes or a chat

study_view-total = { $n } { $n ->
        [one] block
       *[other] blocks
    } in all: { $slots } { $slots ->
        [one] slot
       *[other] slots
    }{ $fits ->
        [1] , fits in the inventory.
       *[0] , that is { $boxes } { $boxes ->
            [one] shulker box
           *[other] shulker boxes
        }.
    }
study_view-blocks-note = Counted as the game does: a door or a bed is one item for two cells, a double slab is two slabs. Air, water and lava are not counted.

study_view-holders = { $n } { $n ->
        [one] container
       *[other] containers
    } in the frame
study_view-things-note = Including what is inside shulker boxes. Click an item and the frame shows where it lies.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = most at { $at }
study_view-ore-by-height = { $name } by height
study_view-ore-deep = In deepslate: { $n }
study_view-ore-all = Show all ores
study_view-ore-note = Only ore is visible inside the frame. Click an ore: only it stays, and below you see at which heights it lies.

study_view-mobs = Animals and mobs
study_view-young = { $n ->
        [one] { $n } baby
       *[other] { $n } babies
    }
study_view-crops = Crops
study_view-ripe = { $n } ripe
study_view-farm-note = Ripe means ready to harvest.

study_view-saved = Everything is as of the world's last save.
