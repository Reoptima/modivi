[Русский](../ru/worlds.md) · [Back to README](../../README.md)

# Worlds and disk space

The main page lists your worlds, and each remembers which mods it was played with. A world's window, opened from its
card, draws the world's map from its region files (where players spent time, structures, portals, players' marks),
shows any place of it in 3D, finds items, blocks, traders and mobs in it, works out where to build a Nether portal,
and can trim the chunks nobody used, with undo. **More → Disk space** shows what the game folder takes and frees what
comes back by itself.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../screenshots/en-world-map.webp">
  <img src="../screenshots/en-world-map.gif" alt="A world's map in the example world Journey, opened from its card: the blocks with the Layers panel open, then coloured by where players were; then the trim's preview in red, Normal and then Very strong, which keeps little more than where players stayed" width="800">
</picture>

**Fair play**, on by itself in survival worlds, shows the map as the players could have seen it: land nobody came near
stays blank paper, and structures appear only where players went.

![Fair play on the map of the example world Journey: blank paper over the land nobody came near, the land the players could see shown with its structures](../screenshots/en-fair-play.webp)

## A world's window: map, advancements, trimming and copies

A world's window opens from the world's card on the main page. It has five tabs: the map, the
advancements, the trim, the world's copies and its disk space. The world of My server opens from the server's page in
the same window, for looking only: [which tabs it has and what is read](together.md#my-server-beta).

- **Map**, drawn from the world's region files as seen from above, in every dimension (mods' ones too):
  - the colour of each block comes from its top texture in the game's jar and the mods' jars; relief is shaded;
  - a **height slice**, as in Xaero's minimap in caves: the map opens cut at the player's height when the player last
    in that dimension was under the land, and always in the Nether;
  - **colours**, one at a time, each with a legend: the blocks; **where players were** (chunks coloured by
    `InhabitedTime`, the time players spent near them); when someone was last there; the disk space each chunk takes;
    unfinished edges (chunks the game only began to make); biomes, named as in the game's language;
  - **over the map**: every player with their bed and last death, the world's spawn and Xaero's Minimap waypoints;
    structures, underground ones included, each as a badge at its middle: the game's kinds drawn in code (no files
    of the game's), a mod's structure with the mod's icon (or its first letter). Zoomed out, badges that would overlap
    become one: the rarest structure's badge with a "+n" count of those under it; Nether portals, each with where it
    leads in the other dimension (to a portal that is already there, or to where the game will build one; a wide
    portal by where one stands in it); things that never appear by themselves
    (beacons, blocks of diamond and netherite, shulker boxes, containers with things in them), told apart from what a
    structure's blueprint put there; chests players opened. Containers with things and opened chests count only in
    chunks players came near (`InhabitedTime` above zero): elsewhere mods' buildings or land generated ahead put them;
  - "Where to build a portal", in 2D and 3D: for a place in the Overworld or the Nether, the block to build its pair
    at, the square the game searches there and the portals in it, and whether the way back returns to the same portal
    or goes on to a third one (a one-way pair). It shows the next step to a pair (build at a given block, or break a
    given portal), what other portals would then lead elsewhere, and a floor height near the point. Portals can be
    marked as to be broken and counted without them. The calculation follows the game's own (26.x): the player's
    position scaled by 8, the 33 × 33 or 257 × 257 search square at any height, the nearest by distance with height,
    the lower of equals, the world border, and the `poi/` records the game searches by. Read from the saved world; nothing is written.
    Its "Road through the Nether" takes two places in the Overworld: each one's pair (judged with the other place's
    portals in the world, so places whose search squares overlap and lead into each other's portals are caught), and the
    road in the Nether between the portals the game takes: its length, compass direction (with the F3 "Facing" number),
    height change, the way along x and then z, the straight distance in the Overworld and sprinting times (5.6 blocks a
    second, from the game's code). The road is drawn on the Nether map and as a strip in 3D, faint where the rock hides
    it. Places are set only in an explicit mode named on a plate over the map or the 3D view (Esc cancels): by a click,
    at a player's last position, at a portal from a list or by typed coordinates; a click outside the mode moves nothing;
  - a click on a chunk opens its card: the structure or biome there, what is worth keeping, how long players stayed
    and when they were last there, the same place in the other dimension and the chunk's size, each with the sign or
    colour the map gives it (a click on a colour shows the map in those colours); pointing at a structure, a find or
    a mark names it by the pointer, and the line under the map gives the block, biome and players' time;
  - a player's card shows their game mode, stats, inventory and ender chest; structures are found by name; the whole
    dimension can be saved as a PNG in Downloads;
  - **search** (Ctrl+F) finds items, traders and mobs as well as players, structures and biomes, in every dimension:
    - **items** by name or enchantment, wherever they are: players' inventories and ender chests, containers, item frames,
      armour stands, mobs, on the ground, also inside shulker boxes, bundles and mods' backpacks. One line per kind with its
      count; its places are listed with their distance, the nearest to the player first: what the player has on them comes
      before, what mobs hold after, other dimensions last (the Nether's places by where a portal would lead). A card
      beside the list shows the item and what else lies in that container. The place found is lit on the map (nearby
      places share a badge with a count, and the map is cut at that height when the place is underground) and in 3D, where
      the camera flies to it and looks straight at it;
    - players, mobs and traders are read when the search is opened; containers once a word is typed (the region files
      are read through in the background, about 0.9 s for 116 MB on one thread);
    - **traders** by what they sell or buy, or by profession. A trader's window shows every offer with the price for the
      chosen player (demand and the villager's gossip counted as the game does) and, with a tick, after curing it of
      being a zombie: right after, and what remains once the temporary part fades;
    - **offers to come**: since 26.1 the game picks trades from data files by random sequences saved with the world, so
      the next levels' offers and the next villagers' ones are computed from the seed, with mods' and data packs' trades.
      Modivi checks itself by drawing everything since the world began and comparing it with what the villagers really
      offer; where that differs, only the possible offers and their odds are shown. Not possible in older versions. With
      fair play on, offers to come are shown only after a click;
    - a layer shows traders (by profession) and another named mobs and pets;
    - **`@mod`** keeps the search to one mod (JEI's syntax: `@mod`, `-@mod` to leave a mod out, `-word`, `"a phrase"`,
      `|` for "or"). After `@` the field offers the mods anything found would come from, with their icons and how much
      each would add; a funnel at the end of the field opens the same mods as ticks, and chips under the field take each
      filter away. The typed words are the only state, so a filter can be copied and typed again. A namespace shared by
      several mods (common tags such as `c`, a library's files) is attributed to the mod whose id it is, else to the one
      mod with blocks or items of its own there, else to nobody;
    - **horses** and other mounts (donkeys, mules, llamas, skeleton and zombie horses, camels): speed in blocks per second
      (the speed attribute × 43.17, as riding moves it on a plain block), the height of a full jump in blocks (the jump
      simulated tick by tick), health and bag slots, each with a bar from the worst to the best that kind can have. A
      kind's places can be listed nearest, fastest or best-jumping first (llamas: roomiest). The attributes are read
      only from the chunks that have a mount in them;
    - **blocks** by name across the whole dimension (an ore together with its deepslate twin), one kind or several at
      once: each block in the list has a tick, and a bar under the list (as over the lists of mods) finds the ticked
      ones in a single read, up to 64 kinds; Ctrl+Enter ticks the line the arrows chose. Before the first search there
      is a question, since the game gives no such hint (none in a creative world or for a spectator; no search at all in
      fair play). The chunks are read in the background nearest the player first, on up to four threads; while the
      game is open, on one at a low priority, so as not to get in its way. The search can be stopped and what was found
      stays. On the map the finds are dots with the number of blocks and their heights (and which of the kinds are
      there), thinned out where they are thick so the map shows between them; a plate has the nearest place, the one
      before and the next with "3 of 27", which kind is at the place shown and where, and a way into 3D, where the
      blocks found are framed. The plates of structures, biomes and spawners step back and forth the same way;
  - **where monsters can appear**, a layer of its own, on the map and in 3D: the cells where the game's rules let a
    monster spawn. Red where it is dark even by day (since 1.18: no light from blocks and the sky's light at 7 or
    less; older worlds by their version's rules), and, when chosen, blue where only at night. Not marked: 24 blocks
    around the world's spawn, the Mushroom Fields and the Deep Dark. On the map it is drawn from 8 pixels per block, in
    3D on the floor of each cell; it stays hidden under the height slice one chose and under fair play's blank
    paper. The rules are read from the game's code; they were not checked against spawns in the game;
  - the map moves by dragging or with the arrow keys and zooms with the wheel or plus and minus. The same as buttons
    (arrows, plus and minus, and in 3D turning, tilting, up and down) are behind **Movement buttons** at the bottom
    right: shown from the start to whoever may need them by what the system or Modivi's Accessibility says (a screen
    reader or voice control, sticky, slow or mouse keys, high contrast, bigger text…), hidden for the rest. The hint
    along the bottom hides with its «?». Both choices are kept, for the map and 3D alike;
  - the game's own keys: F1 hides everything over the map or the 3D view, leaving it alone; F3 shows the block, the
    chunk with its region file and the biome by the pointer; F3+G draws the chunks' and regions' borders at any zoom; F2
    saves the map as a picture (each is a switch or a button too); M goes from the map to 3D and back;
  - **fair play**, on by itself in survival, adventure and hardcore worlds (read from `level.dat`) and off with one
    click, shows only what the player could have seen: land within their sight of the places players have been (the
    game's render distance, or Voxy's or Distant Horizons' when they are installed, read from their settings each time
    the world opens), the rest under the blank paper of an unexplored map; structures and finds only where players
    came near (so are containers, mobs and traders in the search; in a world of several players the search leaves out containers, pets and named mobs); no height slice (in the Nether, as map mods' cave mode shows it: at the players' height, no deeper than 32 blocks), no underground structures
    or spawners, no counts of what is hidden. It guards against seeing by chance, not against cheating: the choice is
    remembered for each world.

![Search (Ctrl+F) for diamond in the example world Journey: the items by kind with how many and where, and beside the list the chest nearest the player with what else lies in it](../screenshots/en-find.webp)

![Diamond ore found all over the example world: a dot in each chunk it lies in, and the plate with the nearest place, 1 of 21,001, the way back and forth, and into 3D](../screenshots/en-blocks.webp)

![Road through the Nether in the example world Nether Road: the places for the two portals on the Nether map with the road between them, and the planner's card with the road's length and the running time](../screenshots/en-road.webp)

- **In 3D** (the 3D button on the map): a square of 8 × 8 or 16 × 16 chunks in the blocks' own models and textures, read
  from the game's jar and the mods' jars, with the biomes' colours and the light the game saved. Nothing is written to
  the world.
  - Far land around it: tiles of real blocks in cells of 2 and 4 blocks (finer where one zooms in), past them rings of
    heights up to 12,288 blocks each way (3,072 blocks on a graphics card without OpenGL 4.5 or `GL_ARB_clip_control`:
    farther than that, depth needs to be reversed). The Nether's bedrock roof and whatever lies on it are left out by default, seen from above and from
    inside its caves (a switch in the 3D panel brings them back); a height cut opens caves in every dimension.
  - **Orbit** turns round a point; **Fly** goes through the blocks as a spectator, or among them as in Creative,
    walking and jumping with their collisions (N switches, as F3+N does in the game). In both, C looks closer, as zoom
    mods do. Search flies to the place found. A click on a villager shows its offers. Nether and End portals lead to
    the other dimension, by the game's rules.
  - With no pointer in the window and the keyboard controlling the view, both Orbit and Fly target the centre.
    Centre a chest, wait for its block information and press Enter. Esc closes the container and returns focus
    to the view. M returns to the map.
  - What is pointed at is told at the top of the view: the block or the mob, what is in it, its mod and place.
    Containers open, also one in another (shulker boxes, bundles, mods' backpacks), and so do players: inventory, ender
    chest, the slots of Trinkets, Curios and Accessories.
  - **What lies in containers nobody opened**: chests (each half of a double one), barrels, dispensers, pots, minecarts
    and boats with a chest, suspicious sand and gravel, mods' containers — whatever the game fills only when it is first
    opened. With «See what's inside» Modivi draws the loot as the game does: the loot tables from the game's jar,
    the mods' jars and the world's data packs in the game's order, the container's seed, the enchantments — and lays the
    things in the same slots, ringed by a dashed line. Pointing at it in 3D shows the same. Where mods change loot by code
    (Fabric events, NeoForge loot modifiers), a table depends on what cannot be known without the game (luck, who opens
    it, another mod's biome), or there is no seed (sand nobody has brushed yet), the lines under the slots say what may
    differ and why, and without a seed what may be there at all. Checked against the game itself on 26.3; for versions
    where Modivi does not foresee traders' offers either, it says it can't yet. Before the loot is shown there is a
    question, since the game gives no such hint (asked once each time the world is opened; none in a creative world or
    for a spectator); with fair play on the button is off. After «yes» the search (Ctrl+F) finds these things too, among
    the others: the place says «not opened yet», the card «May differ», with why on hovering. Until the question is
    answered, a line at the end of the list says how many containers nobody opened there are and asks it.
  - **Who has opened a trial chambers' vault**: pointing at a vault in 3D says which key opens it (an ominous one, the
    ominous key), whether you opened it and who else did, by the names the game folder knows; if nobody did, «Nobody has
    opened it yet». The game remembers only the last 128 who opened one, and then that is said too. "You" is the host
    of a world played alone (also one opened to the network) or the world's only player; on a server with several
    players Modivi does not guess "you" and gives names only. While the search lights the trial chambers, each says
    on the map how many of its vaults you have opened (green once that is all). In fair play only what is about you,
    as in the game itself: there a vault you opened does not light up for you.
  - **Mobs and things**: animals, monsters, villagers, armour stands, item frames, paintings, minecarts, items on the
    ground, standing as the world saved them. The game keeps its mobs' shapes as code, so Modivi runs that code: a small
    reader of Java classes of its own, which reaches no files, network or threads and has limits on steps, time, depth
    and memory. Mods' mobs come from their model classes or GeckoLib files; where no shape is found, the spawn egg's
    icon. Checked with Minecraft 26.3; not checked with older versions.
  - **Players** stand whole at their last places: turned as they looked, in the armour they wear, with elytra and with
    what is in both hands. Their looks are a default skin from the game's jar, the one the game gives that UUID offline:
    Modivi does not know players' own skins and does not go to the network for them. Players are not shown when their
    marks are off on the map, spectators never. Armour trims, elytra and dyed leather are drawn on armour stands, zombies
    and other mobs in armour too, and so are saddles, harnesses and armour on animals. Mods' armour is drawn from their
    equipment files or from its own geo.json model, when the mod's code tells which one it is; armour whose shape a mod
    makes in Java code is not. Models made for adults are left out on babies.
  - **Time of day** (always light, as in the world, or any hour) and, by choice, **beautiful graphics**: the sun's
    shadows, light smoothed over each face, water with waves, reflections and a depth one sees into, clouds, rain and
    snow where it is open above (they come and go over a couple of seconds), a look under water. F2 saves the view as a
    PNG in Downloads, up to 3840 pixels wide.
  - **Inspect**: a ruler between two blocks (the difference along each axis, the blocks counted with both ends, the
    straight distance) and a frame with a handle on each side, which counts what is inside: the blocks it would take to
    build it (in stacks, slots and shulker boxes, with the game's stack sizes), the containers and everything in them,
    the ore by height (inside the frame only the ore is drawn), and the animals and crops with how many are ripe. All of
    it as the world was last saved.
  - **X-ray** (a button, or the X key) hides the natural ground: stone, dirt, sand, the Nether's and the End's rock,
    infested stone (by the game's `sculk_replaceable` tag and the mods' tags), and with it the grass, flowers and snow
    lying on it (the `replaceable` tags). Ore and everything underground show: mineshafts, geodes, buildings; cave walls
    and the top of the land are thin dark glass, water and lava are pale and see-through, and everything is lit the
    same. It stays on till 3D is closed. No question, as with Inspect: these are the world's own blocks; no x-ray in
    fair play.
  - A world being played is only read; changes show once the game saves them: a changed chunk at most every 10 seconds,
    mobs and players every 5 minutes or when a single-player game is paused (read from the code of Minecraft 26.3).

![The example world Journey in 3D: orbiting a base by the sea, the far land up to the horizon](../screenshots/en-3d.webp)

![A mineshaft's minecart with a chest nobody has opened, in 3D: what the game will put in it, each thing ringed by a dashed line, and which mods may add more](../screenshots/en-loot.webp)

![Pointing at a trial chambers' vault in 3D: it opens with a Trial Key, you have opened it, and so have Tomas and Kira (made-up names)](../screenshots/en-vault.webp)

![X-ray in 3D: the stone around a mineshaft is hidden, its corridors and the ores around them show](../screenshots/en-xray.webp)

- **Trim** takes out land players hardly used; the game generates it again, untouched, if someone goes there later.
  There are four ways, from the gentlest, and each takes at least what the one before takes:
  - **Gentle**: only the unfinished edges, chunks the game began to generate and left; the safest trim.
  - **Normal**, the default: chunks where players spent less than a minute and that lie farther than a margin from
    every chunk where they spent a minute or more. The margin is how far finished land is made around a player anyway:
    the game's render distance (`options.txt`), or farther a mod that saves the chunks it generates around players:
    Voxy Server Side with its generation on (only on a server or in a world opened to LAN), Voxy World Gen V2, or
    Distant Horizons in its mode that saves chunks. Mods that build only their own far picture (Voxy, Voxygen,
    Distant Horizons' other modes) do not count: each was checked in the mod's code. Unfinished edges go inside the
    margin too.
  - **Strong**: under two minutes, wherever.
  - **Very strong**: under ten minutes.

  Under **Adjust** the time, the margin (with where its value comes from) and the land kept around players and
  finds can be changed, and the rule narrowed to places nobody visited for a week up to a year; that is a custom way.
  The margin is found in one pass over the rows of the regions read, so its cost grows with the land, not with the
  margin squared. A trim can cover every dimension.
  - Always kept: chunks around every player's position, bed and last death, the world's spawn, waypoints, the things
    above and opened chests. Chunks can also be pinned or picked by hand, with a brush or a frame.
    Drag the frame or click two opposite corners. With the map focused, press Enter, move to the opposite corner
    with the arrows and press Enter again. Each arrow moves the centre by one chunk. Esc cancels the first corner.
    Manual marking with the keyboard uses the centre even if the pointer rests over the map.
    To remove only the chunks marked by hand, choose the usual preset, open its settings and move the time slider
    left to zero. Check the count in the plan. Region files of one world can be restored without an installed game
    version. Close the game first.
  - Chunks picked by hand that the rules would keep (players stayed there, or one of the places or things above is in
    or near them) are shown in a colour of their own and named in a warning, which can take them out of the pick in one
    step (undoable), so they stay, or take the map to them.
  - **Undo and redo** (Ctrl+Z; Ctrl+Y or Ctrl+Shift+Z; two buttons over the map) cover every choice not yet written,
    up to 100 steps.
  - A question with a three-second wait (it can be switched off) comes before anything is written, and only while the
    game and the world are closed. Pins hold in every dimension, chunks picked by hand only in the dimension shown.
  - The trim goes region by region, with its progress, and can be stopped between regions. Each region file is written
    anew, read back and compared chunk by chunk with the old one; before a file is replaced, the old one goes to the
    backup and the journal is updated. What Modivi changed undoes the trim, one entry per dimension; the space is
    freed once that backup is deleted.
- **Advancements** of the game and of mods, for every player of the world: what is made, when, and what is missing.
  - The list is put together as the game does it: the game's jar, the mods (and the mods packed in them), the world's
    data packs that are turned on; a file above replaces the one below, and the load conditions of Fabric, Forge and
    NeoForge are checked. Advancements that have a title are shown; recipes and technical ones are not counted. Hidden
    ones are not given away until they are made, only their number is told.
  - At the top are tiles: all together, the game and each mod, with its own background and how many are made. "All
    together" has "Almost done": advancements that are begun, the nearest to the end first. The game or a mod shows all
    of its advancements with their frames and icons. The pictures come from the files of the game and the mods.
  - An advancement of several parts shows each of them: a biome, a mob, a thing or a structure, named by the
    advancement's own condition in the window's language. "What is missing" lists the rest. When a biome is on the
    explored land, the distance and the direction from the player are given, and "Show" opens the place on the map. In
    fair play only places where players have been are searched. Cave biomes cannot be seen on the map from above, and
    the tab says so.
  - **History**: the days when advancements were made, by the computer's clock.
  - With several players, a menu at the right goes between them: for each, the number of advancements, the time played
    and when they last played; an open advancement shows how many of its parts the others have.
  - Advancements that are neither in the game nor in the mods (a mod was removed) are counted in a line of their own.
    Everything is read in the background when the tab is opened, only what changed is read again while the game is
    played, and nothing is written to the world. Worlds of versions before 1.12 have nothing to show: such advancements
    did not exist yet.

![The Advancements tab of the example world Journey: what is almost done, and the monsters still missing for Monsters Hunted](../screenshots/en-advancements.webp)

- **World recap**: a picture of 1920 × 1080 to keep or to show to friends. The **World recap…** button is in the
  Advancements tab.
  - The picture has a view of the world, the world's name, the player and the days they played, and the number of
    advancements. Ticks choose what to add: up to six numbers from the player's statistics (time, distance, blocks, mobs
    and others) and up to five advancements. Nothing has to be chosen. The set of numbers is remembered.
  - The view is found by itself, in 3D: home (or the spawn point when there is no bed), the place whose chunks were
    loaded the longest, and the place where the player left the world. For each, eight sides, several heights and
    distances are compared; views with nothing to see are not offered. The best one comes first. A view can be turned to
    another side and another time of day; sunrise and sunset are offered only when the sun is in the view or lights the
    place.
  - Other backgrounds: the map from above, a view the player finds in 3D, and a screenshot from the game (PNG or JPG),
    cut to the picture's shape. When the graphics card cannot show the world in 3D, the map and the screenshot are left.
  - `InhabitedTime` is the time of all players together, so in a world of several players the favorite place is named
    accordingly.
  - The picture has no coordinates, no seed and no structure icons.
  - It can be copied, or saved to Downloads. Only the picture is written to the disk; nothing is written to the world.

![World recap of the example world: the finished picture, its numbers with ticks, and the backgrounds to choose from](../screenshots/en-recap.webp)

- **Copies**: a copy of the whole world, and the world put back from one.
  - **Make a copy** writes the zip the game itself makes with its **Make Backup** button: the same name and layout, in
    the game folder's `backups/`. Region files are stored as they are (their chunks are compressed already), so a copy
    takes about as much as the world. The room on the disk is checked first. The copy is written under a temporary
    name, read back and compared, and only then gets its own name: a stopped or failed one leaves nothing behind.
  - The list has this world's copies made by Modivi, by the game, and by FTB Backups 2 and 3, Simple Backups (full
    ones) and Textile Backup, each with its date, size and game version. A file that is damaged or cut short is marked
    and cannot be used.
  - **Put back** asks first and names what will be lost. The copy is unpacked beside the world and checked, then the two
    change places: the present world goes whole to the backup, and What Modivi changed brings it back. The copy stays.
    Paths that lead out of the world, links and programs in a copy are not unpacked.
  - Both only while the game is closed; opening it stops them. Both can be stopped, and then the world is as it was.
  - Each copy has **Show the copy's file** and **Delete the copy**; **Open the list** leads to the copies of all worlds on the Disk
    space screen (below).
- **Disk space**: the world's size by parts and its mods' caches, as on the Disk space screen.

Region files are read in the background: by several threads while the game is closed, by one at background priority
while it runs. A summary of every region is kept in `modivi/maps/` of the game folder, so the next opening reads only
the regions whose files changed. Formats read: region compression gzip, zlib, none and LZ4, `.mcc` files for big
chunks, and chunks from before 1.13 up to 26.3+.

![Disk space: the game folder by kind, what can be freed, the copies of worlds, and the worlds with their sizes](../screenshots/en-space.webp)

## Disk space

**More → Disk space** shows what the game takes on the computer and what can be freed. It replaced the old cleanup
window and keeps everything it did.
- **The whole game folder by kind:** worlds, mods' caches and data, mods with resource packs and settings, game and
  launcher files (versions, libraries, assets, Java), screenshots and maps, logs and crash reports, Modivi's own data,
  and folders Modivi does not know, each with its size and **Show in folder**. Other launchers' games and their shared
  files (Prism Launcher, Modrinth App, CurseForge App, ATLauncher) are listed with their sizes.
- **Marks:** "needed for the game", "comes back by itself", "left by a removed mod", "old", "your own". Worlds,
  screenshots and the maps of Xaero's World Map, Xaero's Minimap and JourneyMap are the player's own: they are shown
  and never offered for deletion. A folder Modivi does not know gets no mark and no button.
- **Mods' caches**, as each mod describes them (sources, documentation, comments in its settings files; the source is
  named next to each rule in `src/space.rs`):
  - Voxy Server Side / LOD Server Support: `<world>/vss-lod/`, "derived data, always safe to delete";
  - Voxy: `<world>/voxy/`, and `.voxy/` for servers; rebuilt from chunks, or for a whole world with
    `/voxy import current`;
  - Distant Horizons: `DistantHorizons.sqlite` in each dimension's `data/`, and `Distant_Horizons_server_data/`;
  - Bobby: `.bobby/`; Fabric Loader: `.fabric/processedMods/`, copies of nested mods it never removes;
    Mixin: `.mixin.out/class/`, debug output it wipes at every start;
  - ReplayMod's `.replay_cache/` and Farsight's `farsightpreview/`.

  The player's own, shown and never offered: recordings (ReplayMod, Flashback, Simple Voice Chat, AudioPlayer, Voice
  Chat Recording), copies of worlds (the game's `backups/`, FTB Backups, Advanced Backups, Simple Backups, Textile
  Backup, Fast Backups), Ledger's block log, VoxelMap's map, Litematica's and Create's schematics. Maps drawn for the
  browser (BlueMap, squaremap, Dynmap) are rebuilt by their mods but not offered: redrawing takes hours.

  A cache whose mod is no longer in the game (enabled or disabled) is marked as a leftover.
- **Copies of worlds** (**Show copies**): every copy the game, Modivi, FTB Backups 2 and 3, Simple Backups and Textile
  Backup made, grouped by world, with its date, maker and size.
  - Nothing is ticked beforehand, and copies are never part of **Can be freed**: when they take more than 1 GB, a line
    under it only leads here. **Select all but the newest** leaves the newest whole copy of each world and skips worlds
    that are no longer in the game; those are listed apart, since their copies are all that is left of them.
  - **Put back…** at each whole copy of a world that is no longer in the game brings the world back, as on its Copies tab.
    The question says when the copy is from another game version. What Modivi changed undoes it.
  - The question before deleting names what stays of each world, says so when a copy is the last one, and when undoing a move to
    another game version relies on it: after that the undo brings back the game, but not that world. For the last copy
    of a world that is no longer in the game the three-second wait cannot be switched off.
  - Deleting is permanent and only while the game is closed; this is checked again before each copy. A file is deleted
    only if it is still the one that was shown, has a dated name in one of these mods' folders and holds exactly one
    world, and no folder on the way to it is a link. Everything else in those folders stays, and its size is shown.
  - Simple Backups adds changes to its newest full copy, so that one can only go together with all the older ones. FTB
    Backups 3 keeps showing deleted copies in its list in the game. Copies by Advanced Backups and Fast Backups are
    counted, but not listed or deleted: they are stored in other formats.
- **Can be freed:** caches that come back by themselves, leftovers of removed mods, old logs, crash reports beyond the
  ten newest, backups older than a month and the icon cache, each with a tick and what happens after it is gone.
  Deleting is permanent, so it asks first, and the button opens only after three seconds (the wait can be switched
  off, see Settings). Mods' caches are deleted only while the game is closed; the list of paths is checked again
  against the known caches before anything goes.
- **Mods' settings that fill the disk**, taken from the comments in the mod's own settings file. Example: Voxy Server
  Side generating new terrain up to 512 chunks around the player (which grows the world files), or keeping an
  unlimited store of far terrain; Voxygen building Voxy's far picture around the player. Each hint offers values
  (within the ranges the mod's file gives) with what each one gives, for example "an area 4 times smaller" or "Voxy
  draws only up to 218 chunks"; the chosen one is written after a question, and the old file goes to the history of
  changes. **Open the mod's settings** opens Modivi's settings editor at that setting.
- **How far land works:** a scheme drawn in code shows the player, the game's render distance, Voxy's far picture
  and how far a mod creates real terrain, with numbers from the settings files. In a world's window each far-land
  file is explained: what it is, what happens if it is deleted, and how trimming relates to it (terrain a mod created
  is real chunks that trimming can remove and the mod can create again; far pictures and stores are separate files).
- **One world:** the world's window (opened from its card on the main page) shows its terrain by dimension, players,
  data, data packs and its mods' caches, with the same freeing.
- **On the main page**, a quiet line appears when more than 1 GB can be freed.
