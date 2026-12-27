# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Drag the map with the mouse; scroll to zoom in and out. Click a place to see what is there.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] block
       *[other] blocks
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Layers
    .tip = The map's colors and what to show on it
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Fair play
    .on = The map as in survival: the land players could see and the structures they came near. The rest is under fog; no underground places or spawners, and a slice only in the Nether. Click to show everything.
    .off = Show the map as in survival: fog where players could not see, no underground places, no spawners, no structures they never came near.
# Under the pointer, over land in fair play's fog.
world_map-fog = In the fog: players never saw this far
world_map-bare-back = Bring everything back onto the map (F1 or Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Movement buttons
    .tip = Arrows, turning, up and down, nearer and farther as buttons, for anyone who finds the mouse or the keys awkward. The mouse and the keys work without them too.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Hint
    .tip = Show or hide the hint at the bottom
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Lists
    .tip = Players, marks, structures, what is worth keeping and signs of players
# For a screen reader: the map's name, and what is said after it.
world_map-map = World map
    .tip = Arrow keys move the map, plus and minus zoom in and out, Home goes to the player, M opens the 3D view. Everything on the map is also in “{ world_map-lists }”.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = This world has no land saved — the map has nothing to show.
    .old = This world's land is saved in the format of very old game versions (before 1.2) — Modivi cannot draw it.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = To the player (Home)
    .none = No players in this dimension
world_map-whole = The whole world
world_map-nearer = Closer (+)
world_map-farther = Farther (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Move the map left (left arrow)
world_map-up = Move the map up (up arrow)
world_map-down = Move the map down (down arrow)
world_map-right = Move the map right (right arrow)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Height
world_map-height-top = Surface
    .tip = The land from above, as seen from the sky.
world_map-height-whole = Whole
    .tip = All of the Nether, not cut.
world_map-height-slice = Slice
    .tip = Shows what is below this height, like Xaero's minimap does in caves.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D view (M): the area around the chunk picked (a trial)
    .back = Back to the map (M or Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Part of the world in 3D
    .tip = Arrows and W A S D move, Q and E turn, R and F tilt, plus and minus bring it closer or farther, C looks closer, M or Esc goes back to the map.
# Along the view's bottom.
world_map-3d-hint = Drag to move it, drag with the right button to turn it; scroll to bring it closer or farther. C looks closer, M goes back to the map.
world_map-3d-making = Building the area…
world_map-3d-empty = No saved land here — nothing to show.
world_map-3d-unsupported = This computer's graphics card can't show the 3D view.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Show an area of { $n } × { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Turn left (Q)
world_map-3d-right = Turn right (E)
world_map-3d-up = Look from above (R)
world_map-3d-down = Look from the side (F)
world_map-3d-move-left = Move left (left arrow or A)
world_map-3d-move-ahead = Move forward (up arrow or W)
world_map-3d-move-back = Move back (down arrow or S)
world_map-3d-move-right = Move right (right arrow or D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Distance
    .tip = The land around shows about { $n } { $n ->
        [one] block
       *[other] blocks
    } each way. The nearer, the easier for the graphics card.
world_map-3d-reach-near = Near
world_map-3d-reach-middle = Middle
world_map-3d-reach-far = Far
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Orbit
    .tip = The camera circles the point it looks at
world_map-3d-fly = Fly
    .tip = Fly yourself, as a spectator in the game: W A S D, Space goes up, Shift goes down
# A tick while flying: off, one walks.
world_map-3d-through = Through blocks
    .tip = Untick (or press N) to fly as in Creative: walls stop you, Space twice to land on your feet or take off.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D view
    .tip = The sky and the time of day, beautiful graphics, what to show and the quality.
world_map-3d-sky = Sky
world_map-3d-show = Show
world_map-3d-quality = Quality
world_map-3d-own = Custom
world_map-3d-parts = Area and distance
world_map-3d-light-fancy = With beautiful graphics the light is always on.
world_map-3d-hour-strip = Drag the sun: the time of day. The arrows move a quarter of an hour.
world_map-3d-saving = Economy
    .tip = Less memory and less work for the graphics card: an 8 × 8 area, only the near land.
world_map-3d-usual = Normal
    .tip = A 16 × 16 area, all the distant land, the nearer part of it made of blocks.
world_map-3d-full = Full
    .tip = Like “{ world_map-3d-usual }”, but the land made of blocks is visible much farther.
world_map-3d-size = Area
world_map-3d-fine = Distant land
    .tip = Real blocks with textures and trees up to { $n } blocks around (0: colors and heights only)
world_map-3d-fine-plain = Plain
world_map-3d-fine-blocks = Blocks
world_map-3d-fine-all = Blocks, farther
world_map-3d-things = Mobs and items
    .tip = Animals, monsters, villagers, stands, frames, paintings and things on the ground, where the game saved them.
world_map-3d-roof = Nether roof
    .tip = The layer of bedrock over the whole Nether, and whatever lies on it. Without the roof, you can see the caves under it from above.
world_map-3d-thing-baby = Baby
world_map-3d-thing-tame = Tamed
world_map-3d-thing-health = Health: { $n }
world_map-3d-thing-wears = Wears: { $list }
world_map-3d-thing-inside = Inside: { $list }
world_map-3d-hour = Time of day
    .tip = Only in this view: nothing changes in the world itself.
world_map-3d-hour-plain = Always light
world_map-3d-hour-world = As in the world
world_map-3d-hour-dawn = Sunrise
world_map-3d-hour-noon = Day
world_map-3d-hour-dusk = Sunset
world_map-3d-hour-night = Night
world_map-3d-fancy = Beautiful graphics
    .tip = Sun shadows, soft light, waves and reflections, clouds, weather. The graphics card works much harder and Modivi takes more memory.
world_map-3d-fancy-none = This computer's graphics card can't show beautiful graphics.
world_map-3d-weather-clear = Clear
world_map-3d-weather-cloudy = Cloudy
world_map-3d-weather-rain = Rain
world_map-3d-weather-snow = Snow
world_map-3d-shoot = Picture of the view without the buttons, into “Downloads” (F2)
world_map-3d-light = Light as in the game
    .tip = Torches, lava and windows shine as saved in the world. Caves never get completely dark.
world_map-3d-moving = Water, fire, leaves and grass move
    .tip = While this is on, the graphics card works all the time.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Click to see what is inside
world_map-3d-chest-right = Right-click to see what is inside
world_map-3d-chest-player-click = Click to see what they carry
world_map-3d-chest-player-right = Right-click to see what they carry
world_map-3d-chest-none = There is nothing to open here.
world_map-3d-chest-player = Player
world_map-3d-chest-worn = Worn
world_map-3d-chest-hand = Off hand
world_map-3d-chest-carried = Inventory
world_map-3d-chest-ender = Ender Chest
world_map-3d-chest-ender-of = Ender Chest: { $who }
world_map-3d-chest-more = Hands and the rest
world_map-3d-chest-taken = { $n } of { $all } used
world_map-3d-chest-hint = Little squares in the corner mean there is something inside. Click to open it; Esc goes back.
world_map-3d-chest-free = { $name }: empty
world_map-3d-chest-look = { $name } (for looks)
world_map-3d-chest-place = { $place ->
    [head] Head
    [chest] Body
    [legs] Legs
    [feet] Feet
   *[hand] Off hand
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Durability: { $left } of { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] block
       *[other] blocks
    }
world_map-3d-north = Face north
world_map-3d-surface = To the surface
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, facing { $way ->
        [north] north
        [east] east
        [south] south
       *[west] west
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, facing { $way ->
        [north] north
        [east] east
        [south] south
       *[west] west
    }, { $speed } { $speed ->
        [one] block
       *[other] blocks
    } a second
# Buttons while flying.
world_map-3d-rise = Up (Space)
world_map-3d-sink = Down (Shift)
world_map-3d-faster = Faster (plus or the wheel)
world_map-3d-slower = Slower (minus or the wheel)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Click the view to look around with the mouse, Esc lets it go. W A S D to fly, Space and Shift go up and down, Ctrl goes faster, the wheel sets the speed, C looks closer, M goes back to the map. { $mode ->
        [through] N to fly among blocks, as in Creative.
       *[soars] Space twice to walk, N to go through blocks.
    }
world_map-3d-walk-hint = Click the view to look around with the mouse, Esc lets it go. W A S D to walk, Space to jump, Ctrl to run, Shift to sneak, C to look closer, M to go back to the map. Space twice to fly, N to go through blocks.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Fully grown
world_map-3d-grown = { $n }% grown
world_map-3d-power = Signal: { $n } of 15
world_map-3d-honey = Honey: { $n } of { $all }
world_map-3d-zoom = Look closer (hold C, scroll for more)
world_map-3d-gate-none = Nobody has been where this portal leads yet: { $place }.
world_map-3d-gate-click = Click to go through the portal
world_map-3d-gate-right = Fly in or right-click to go through the portal
world_map-3d-live = The world is open in the game: the view updates as the game saves.
    .server = The server is running: the view updates as it saves the world.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } respawns here
world_map-3d-respawn-someone = Someone's respawn point (the player's name is unknown)
world_map-3d-loot = Nobody has opened it yet: the game puts the loot in when it is opened.
world_map-3d-empty-inside = Empty inside
world_map-3d-more = …and { $n } more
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
    }, { $size } on the graphics card, built in { $ms } ms

world_map-3d-trader-right = Right-click to see the trades
