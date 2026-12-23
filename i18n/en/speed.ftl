# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Mods for speed, a render distance your computer can handle, and memory for the game.
speed-home = Is the game slow? I'll tell you which mods speed it up and what to change.
    .button = Speed up the game

## The screen
speed-title = Is the game slow?
speed-about = What helps the game run faster: mods for speed, what gets in its way, how far it draws the world, and how much memory it has.

speed-trouble = What gets in the way
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine and { $with } don't work together: the game may not start, or run even slower. Better keep { $with }.
    .button = Turn off OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } and { $second } do the same job and get in each other's way. One is enough.
    .button = Turn off { $second }
# $name: the shader pack.
speed-shaders = The “{ $name }” shaders are on. They look great, but they are the hardest thing for the video card. If the game is slow, try without them.
    .button = Turn off shaders

speed-mods = Mods for speed
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Only well-known mods.
       *[other] Only well-known mods that millions of players use.
    } Checked on Modrinth: they are out for { $game }.
speed-asking = Looking on Modrinth for what there is for { $game }…
speed-no-loader = Mods go in together with a mod loader: Fabric, NeoForge or another. This game version has none.
speed-offline = Couldn't ask Modrinth. Check the internet connection.
    .button = Try again
speed-all-set = Everything important for speed is already here.
# $names: the mods for speed that are here.
speed-already = Already here: { $names }
speed-install = Install
    .tip = I'll download it from Modrinth with everything it needs. It can be removed in “{ history-title }”.
speed-turn-on = Turn on
    .tip = It's already here, just turned off. I'll turn it on.
# $n: how many mods.
speed-install-all = Install all: { $n }
    .tip = I'll download them from Modrinth with everything they need. One button in “{ history-title }” puts it all back.

# What each mod does.
speed-mod-sodium = Draws the world much faster. Usually gives the most frames per second.
speed-mod-embeddium = Draws the world much faster. It's Sodium for Forge and NeoForge.
speed-mod-lithium = Speeds up the world itself: mobs, machines, physics. Nothing in the game changes.
speed-mod-canary = Speeds up the world itself: mobs, machines, physics. It's Lithium for Forge.
speed-mod-ferritecore = The game needs less memory.
speed-mod-modernfix = The game starts faster and takes less memory.
speed-mod-immediatelyfast = Draws text, icons and items on the screen and in menus faster.
speed-mod-entityculling = Doesn't draw mobs and chests hidden behind walls.
speed-mod-moreculling = Doesn't draw sides of blocks that can't be seen anyway, such as inside leaves.
speed-mod-dynamicfps = When the game is minimized or you're in another window, it barely loads the computer.
speed-mod-badoptimizations = Cuts out needless work with the sky, the light and maps in hand.
speed-mod-c2me = Creates and loads new parts of the world faster.
speed-mod-scalablelux = Works out light faster, so the world loads faster.
speed-mod-slipstream = Gets finished frames onto the Mac's screen faster.
speed-mod-gla = Gives the game OpenGL 4.6 instead of Apple's older 4.1: complex shaders and mods like Voxy ask for it. Part of its code is closed: the author doesn't publish it.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Render distance
# $render, $sim: chunks now.
speed-distance-now = Now: render distance { $render } { $render ->
        [one] chunk
       *[other] chunks
    }, simulation distance { $sim } { $sim ->
        [one] chunk
       *[other] chunks
    }
speed-distance-about = Render distance is how far you see the world. Simulation distance is how far around you the world lives: plants grow, mobs walk. The less, the easier for the computer.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = The computer has { $gb } GB of memory. It can handle render distance { $render } and simulation distance { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Render distance is already lower, and Modivi won't raise it.
       *[sim] Simulation distance is already lower, and Modivi won't raise it.
    }
speed-distance-ok = Just right for a computer with { $gb } GB of memory.
speed-distance-set = Set { $render } and { $sim }
    .tip = The fog comes closer, and the game runs faster. It can be undone in “{ history-title }”.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = When the game runs short of memory, it freezes in jerks or crashes: then give it more. If it has enough, extra memory won't make it faster. { setup-memory-hint }
speed-no-file = The game has no settings of its own yet. Start it once, and the distance can be changed here.
speed-next-start = The game picks up the changes the next time it starts. Any of them can be undone in “{ history-title }”.
