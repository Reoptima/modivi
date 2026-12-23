world_share-title = A world with its mods

world_share-about = Mods from Modrinth go in as links — they download by themselves for whoever opens the file. Other mods and the world itself go inside the file.

world_share-none = No worlds yet: play in “Singleplayer” first.

world_share-measuring = measuring…

world_share-mods = This world's mods and what they need: { $n }

world_share-mods-all = All your switched-on mods: { $n }

world_share-unknown = This world doesn't remember which mods it was played with, so I'll put in all your switched-on mods.

world_share-all = Also put in my other switched-on mods
    .tip = A minimap, speed mods and the like: you can get into the world without them, but playing with them feels familiar.

world_share-lacking = This world was also played with these mods, but you don't have them now or they're switched off, so they won't go into the file ({ $n }): { $names }.

world_share-running = If this world is open in the game right now, go out to the main menu: the game keeps changing an open world.

world_share-save = Save to “Downloads”

world_share-saving = Saving: { $done } of { $total }

world_share-saved = Done: “{ $file }” is in “Downloads”.

world_share-send = Send this file like any other: in a chat or on a USB stick. Whoever gets it chooses it in Modivi, under “{ sharing-take }”, or drags it into the window. The world appears in their “Singleplayer”, and Modivi installs the mods once they tick them.

world_share-show = Show the file

world_share-failed = Couldn't save the world: { $error }

world_share-open = { $os ->
    [windows] it's open in the game right now. Go out to the main menu and try again.
   *[other] { copies-game-open }
}

world_share-gone = this world is no longer in the game folder.
world_share-link = there's a link to another place in the world's folder: “{ $name }”. Such a world can't be taken whole.

world_share-file = World { $world } { $time }

world_share-summary = The world “{ $world }” with its mods. Made in Modivi

world_share-put = The world “{ $world }” is in place

world_share-put-skipped = The world “{ $world }” is in place. Programs skipped: { $n } — the world doesn't need { $n ->
        [one] it
       *[other] them
    }.

world_share-odd = something is wrong with the world file, so I won't install it
