# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

space-title = Disk space
space-tile = How much your worlds, mods and caches take, and what can be freed.
space-about = What takes room in the game folder, and what of it can go without losing anything.
space-counted = Counted { $when }
space-counting = Counting…
space-again = Count again
    .tip = Read every folder again, not only the ones where something changed
space-first = Counting what takes how much. No need to wait: it runs in the background.
space-folder = Game folder — { $size }
space-everything = With other launchers' games — { $size }
space-reveal = Show in folder

space-group-worlds = Worlds
space-group-caches = Mods' caches and data
space-group-build = Mods, resource packs and settings
space-group-game = Game and launcher files
space-group-yours = Screenshots, maps and recordings
space-group-logs = Logs and crash reports
space-group-modivi = Modivi's data
space-group-other = Other

space-label-needed = needed for the game
    .tip = Without it, the game or its mods won't start.
space-label-regen = comes back by itself
    .tip = The mod or program makes it again when it's needed. The mod says so itself.
space-label-leftover = left by a removed mod
    .tip = The mod that needs it is no longer in this game.
space-label-old = old
    .tip = Old files that are no longer used.
space-label-yours = your own
    .tip = Worlds, screenshots and maps. They won't come back by themselves, so they aren't in “{ space-free-title }”.

space-what-world =
    .tip = The world without mods' caches: land, players, items. Click “Details” to see what's in it.
space-what-mods = Mods
    .tip = The mods folder: this game's mods.
space-what-packs = Resource packs
    .tip = The resourcepacks folder.
space-what-shaders = Shaders
    .tip = The shaderpacks folder.
space-what-config = Mod settings
    .tip = The config folder: mods' settings.
space-what-versions = Game versions
    .tip = The game itself, for every version the launcher installed.
space-what-libraries = Libraries
    .tip = Parts of the game and the mod loader that the launcher downloads.
space-what-assets = Game sounds and languages
    .tip = The assets folder: sounds, music and languages of all game versions. The launcher downloads them.
space-what-runtime = Java for the game
    .tip = The Java the launcher downloaded to run the game.
space-what-launcher = Launcher files
    .tip = Logs, settings and temporary files of the Minecraft Launcher itself (bin, webcache2). Which of them come back by themselves is not known.
space-what-screenshots = Screenshots
    .tip = Pictures you took in the game (F2).
space-what-xaero-map = Xaero's World Map
    .tip = The map of the places you've been, in worlds and on servers. It isn't a cache: it won't come back by itself.
space-what-xaero-points = Xaero's Minimap waypoints
    .tip = Waypoints on the minimap: home, a mine, portals.
space-what-journeymap = JourneyMap map
    .tip = The map of the places you've been, and its waypoints. It won't come back by itself.
space-what-logs = Game logs
    .tip = What the game wrote about itself during the last start.
space-what-old-logs = Old game logs
    .tip = Packed logs of earlier game starts (.log.gz files).
    .after = The logs of earlier starts go. The game writes new ones by itself.
space-what-crashes = Crash reports
    .tip = The last 10 reports: they show why the game closed.
space-what-old-crashes = Old crash reports
    .tip = All crash reports but the last 10.
    .after = The last 10 reports stay.
space-what-backups = Backups for “{ history-title }”
    .tip = Modivi puts replaced and removed files here, so any change can be undone.
space-what-old-backups = Backups older than a month
    .tip = Backups of files from changes made more than a month ago.
    .after = Those changes can no longer be undone in “{ history-title }”.
space-what-icons = Mod icons
    .tip = A stock of pictures for the mod list.
    .after = The icons are downloaded again when they're needed.
space-what-modivi = The rest of Modivi
    .tip = What Modivi remembers about mods and worlds, to check faster.
space-what-voxy = Voxy: far land
    .tip = Voxy keeps this world's far land here, to draw it far beyond the usual render distance.
    .after = Voxy builds it again by itself: around you while you play, and the whole world at once with the /voxy import current command in that world.
space-what-voxy-servers = Voxy: servers' far land
    .tip = Voxy keeps here the far land of the servers you played on.
    .after = The servers' far land goes. It comes back once you play there again.
space-what-vss = { $name }: land store
    .tip = The mod prepares far land here in advance, to show it faster. The mod itself says this is derived data that is always safe to delete.
    .after = The mod builds the store again when it's needed.
space-what-vss-client = { $name }: mod data
    .tip = What the mod downloaded from servers, and its own working files.
space-what-dh = Distant Horizons: far land
    .tip = Distant Horizons keeps this world's far land here.
    .after = If Distant Horizons is in the game, it builds it again by itself.
space-what-dh-servers = Distant Horizons: servers' far land
    .tip = Distant Horizons keeps here the far land of the servers you played on.
    .after = The servers' far land goes. It comes back wherever you go again.
space-what-bobby = Bobby: servers' land
    .tip = Bobby remembers the land a server sent, to see farther than the server allows.
    .after = The remembered land goes. Bobby remembers it again once you play there.
space-what-fabric = Fabric: copies of nested mods
    .tip = At every start, Fabric puts here the mods nested inside other mods. Old copies stay behind.
    .after = Fabric puts the copies it needs back at the next game start.
space-what-mixin = Mixin: debugging copies
    .tip = Copies of the game's changed code, for finding bugs. Mixin wipes them itself at every start.
    .after = Nothing is lost: these are only copies for debugging.
space-what-recordings = { $name }: recordings
    .tip = Recordings of the game or of voices that you made. They won't come back by themselves, so Modivi never offers to delete them.
space-what-replay-cache = ReplayMod: files for watching
    .tip = ReplayMod prepares recordings here for watching and clears them away itself after a week.
    .after = ReplayMod prepares them again when you open a recording.
space-what-world-backups = Copies of worlds
    .tip = Copies of worlds made by the game or by a backup mod. If something happens to a world, it can be brought back from a copy. Those you don't need can be deleted.
space-what-web-map = { $name }: map for the browser
    .tip = Pictures of the world's map that the mod draws for viewing in a browser. The mod draws them again by itself, but that can take hours, so Modivi doesn't offer to delete them.
space-what-voxelmap = VoxelMap's map
    .tip = A map of the places you've been to on servers. It won't come back by itself.
space-what-schematics = Building schematics
    .tip = Litematica's and Create's building schematics. They're yours: they won't come back by themselves.
space-what-farsight = Farsight: servers' land
    .tip = Farsight remembers the land a server sent, to see farther.
    .after = The remembered land goes. Farsight remembers it again when you play there.
space-what-essential =
    .tip = Files of the Essential mod: mostly what it downloaded, but its sign-in to accounts is there too. Modivi doesn't touch them.
space-what-block-log = Log of changed blocks
    .tip = Ledger writes down who placed or broke which block, so it can be rolled back. The log won't come back by itself.
space-what-other =
    .tip = Modivi doesn't know this folder. Its size is shown; what's in it is best checked yourself.
space-what-loose = Files in the game folder
    .tip = The game's settings (options.txt), the server list and other files right in the game folder.
space-what-terrain = Land: { $dim }
    .tip = Blocks, creatures and buildings. This is the world itself.
space-what-players = Players
    .tip = Items, advancements and statistics of this world's players.
space-what-world-data = World data
    .tip = Maps, raids, mods' data and whatever else the world keeps about itself.
space-what-datapacks = Data packs
    .tip = This world's data packs.
space-what-world-rest = The rest
    .tip = The world's other files: its picture, its settings and mods' folders.
space-after-leftover = The mod that needed this is not in the game. If you install it again, it makes this again.
space-dim-overworld = Overworld
space-dim-nether = Nether
space-dim-end = The End
space-in-world = in the world “{ $name }”
space-in-world-full = { $what } in the world “{ $name }”
space-world-open = Details
    .tip = Open the world's window: what takes room in it and what can be freed

space-free-title = Can be freed
space-free-hint = Only what comes back by itself, what removed mods left, and old files. Tick what to remove.
space-free-button = Free { $size }
space-free-none = Nothing to free: there are no caches that come back by themselves, no leftovers of removed mods and no old files.

space-ask = Delete { $size } for good?
    .text = This won't go into “{ history-title }”: it can't be undone.
space-ask-go = { common-delete-forever }
space-ask-wait = Wait a couple of seconds and look at what will go
space-ask-game = Close the game first
    .text = While the game is open, these files are in use. The button unlocks once the game is closed.
space-ask-setting = Change a setting of { $name }?
    .text = The old settings file is kept in “{ history-title }”: it can be put back.
    .ok = Change
space-ask-row = { $setting }: { $then }
space-ask-was = Now: { $was }
space-freed = Freed { $size }
space-locked = Couldn't delete: the files are in use. Close the game and try again.
space-not-batch = That isn't a backup from “{ history-title }”, so I won't delete it.

space-hint-land = { $name } creates new land up to { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } around the player. The land of such worlds already takes { $size }.
    .more = The mod says so in its own settings: this makes the world's files grow. The land already made stays, whatever you pick.
space-hint-store = { $name } keeps a store of far land with no limit: { $size } now.
    .more = The mod says such a store can be as big as the world itself. It is ready-made far land: you can delete it above, and the mod builds it again.
space-hint-store-cap = { $name } keeps a store of far land of up to { $cap }: { $size } now.
space-hint-gen = { $name } builds Voxy's far picture up to { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } around the player. Voxy's picture in all worlds already takes { $size }.
    .more = It makes no [chunks](term-chunk) of the world for that, the mod says: only Voxy's folder grows.
    .ticket = It builds it through the game's usual [chunks](term-chunk), but does not save them into the world: only Voxy's folder grows.
space-hint-detail = { $name } builds a detailed ring of far land { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } wide. Voxy's picture in all worlds already takes { $size }.
    .more = The mod says such a ring can take a few gigabytes for every 100 [chunks](term-chunk) of width.
space-hint-set = Set: { $value }
space-hint-tune = Open the mod's settings
    .tip = Find this setting among all the mod's settings
space-hint-file = Show the settings file
space-value-chunks = { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
space-value-land-off = Don't create
space-value-store-off = Turn the store off
space-value-gen-off = Don't build
space-value-ring-off = No ring
space-value-unlimited = No limit
space-value-cap = Up to { $size }
space-gb = { $n } GB
space-value-now = { $value }, now
space-about-now = That's how it is now.
space-about-land-off = No new land will be created. Far away, { $name } will show only the land that already exists in the world.
space-about-land = Land will be created up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    } around, that is { $blocks } { $blocks ->
        [one] block
       *[other] blocks
    } each way.
space-about-gen = The picture will be built up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    } around, that is { $blocks } { $blocks ->
        [one] block
       *[other] blocks
    } each way.
space-about-less = An area { $k } { $k ->
        [one] time
       *[other] times
    } smaller than now: it will take less space.
space-about-more = An area { $k } { $k ->
        [one] time
       *[other] times
    } bigger than now: it will take more space.
space-about-bit-less = A slightly smaller area than now.
space-about-bit-more = A slightly bigger area than now.
space-about-voxy-same = As far as Voxy draws.
space-about-voxy-far = Voxy draws only up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }: what lies farther will take room but won't be seen.
space-about-default = That's what the mod sets by itself when it's just installed.
space-about-gen-off = Voxygen won't build anything. Far away there will be only what you saw yourself.
space-about-gen-off-vss = Voxygen won't build anything. Far away there will be what you saw yourself and what { $name } sent.
space-about-store-off = The mod will stop keeping a store and prepare far land anew each time. The store already made stays on the disk until you delete it.
space-about-unlimited = The store grows with no limit: the mod says it can be as big as the world itself.
space-about-cap = The mod will keep no more than { $size } of far land ready, and prepare the rest anew when it's needed. That's extra work for the computer.
space-about-cap-slow = The mod takes the extra away little by little, not at once. To free the room at once, delete the store above: the mod builds it again, but no bigger than this.
space-about-detail-off = No detailed ring: the rough horizon starts right past the radius.
space-about-detail = A detailed ring { $n } { $n ->
        [one] chunk
       *[other] chunks
    } wide.
space-about-narrower = It's narrower than now: it will take less room.
space-about-wider = It's wider than now: it will take more room.
space-knob-land = Radius of { $name }
space-knob-store = Store of { $name }
space-knob-gen = Radius of { $name }
space-knob-detail = Detailed ring of { $name }
space-far-title = How far land works
space-far-you = You
space-far-view = The game's own render distance
    .line = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. This is the real world, drawn by the game itself.
space-far-voxy = Voxy's far picture
    .line = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. It's only a picture: the world itself doesn't change from it.
space-far-vss-make = { $name } creates real land
    .line = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. These are new chunks of the world: its files grow from them.
space-far-vss-send = { $name } sends far land
    .line = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, only the land that already exists in the world.
space-far-gen = { $name } builds a picture for Voxy
    .line = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. No chunks of the world are made for that.
    .ticket = Up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, through the usual chunks, but they are not saved into the world.
space-far-scale = The circles are not to scale: otherwise the usual render distance would be a dot.
space-why-title = What these files are, and what happens if you delete them
space-why-land = The world's land — { $size }
    .what = This is the world itself: everything you saw and built.
    .vss = { $name } also adds here the new land it creates far away, up to { $n } { $n ->
        [one] chunk
       *[other] chunks
    } around.
    .after = Modivi doesn't offer to delete it: it's yours.
space-why-voxy = Voxy's far picture — { $size }
    .what = A picture of the world far away, to see far. The world itself doesn't change in it.
    .after = If you delete it, the world stays as it was. Around you, Voxy builds the picture again while you play.
    .vss = To make { $name } send the far land again, its settings (in the video settings) have a “Re-download Terrain” button.
    .gen = { $name } builds its part again by itself: Modivi removes its list of what it already built too.
space-why-store = Store of { $name } — { $size }
    .what = Ready-made far land, to send it to Voxy faster. The world itself doesn't change from it.
    .after = If you delete it, the world and Voxy's picture stay as they were. The mod builds the store again when it sends land again.
space-why-dh = Distant Horizons — { $size }
    .what = A picture of the world far away for Distant Horizons. The world itself doesn't change in it.
    .after = If you delete it, the world stays as it was, and Distant Horizons builds the picture again.
space-why-trim = Trimming and these files
    .text = Trimming removes only chunks of the world where hardly anyone has been. Far pictures and mods' stores are separate files: trimming doesn't touch them, and everything far away stays visible.
    .vss = But the land { $name } created is real chunks: trimming can remove them, and the mod will create them again while creating is on and the radius is the same. So lower the radius above first.

space-home = { $size } can be freed: mods' caches and old files.

space-big = Biggest mods and packs
    .hint = If you don't need one of them, open it and click “{ pages-remove }”.

space-others = Other launchers
    .about = Their games live in their own folders. To see a game in detail, open it here.
space-others-shared = Shared files: game versions, libraries, Java
space-others-shown = open now
space-others-open = Open
    .tip = Show this game in Modivi
space-official = Official launcher

space-world-total = The world takes { $size }
space-world-caches = of that, mods' caches — { $size }
space-what-downloads = Unfinished downloads
    .tip = Pieces of files whose download broke off. Tried again, Modivi carries on from them.
    .after = If such a download is tried again, it starts from the beginning.
