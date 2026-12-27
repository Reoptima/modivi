## “Install alongside”: a newer game version as an installation of its own beside the old one
## $from: the old game's version ("26.3"); $to: the new one's.

# The two cards at the top of the question of a move.
beside-way-move = Move
    .about = This same game becomes { $to }. Change your mind and one button brings it back.
# The other card, and the button that does it.
beside-way = Install alongside
    .about = { $from } stays as it is, and { $to } becomes a separate installation with its own folder.
beside-title = Install Minecraft { $to } alongside?

## The box of worlds
beside-worlds = I'll copy worlds into the new game
    .about = In { $from } they stay as they are. From then on they are separate worlds: what you build in one won't appear in the other.
beside-reading = Looking at worlds and settings…
# $count: how many worlds, $worlds: their names in quotes; $n: how many mods, $mods: their names.
beside-lost = { $count ->
        [1] In the copy of the world { $worlds }
       *[other] In the copies of the worlds { $worlds }
    }, items from { $mods } will disappear: { $n ->
        [1] this mod isn't
       *[other] these mods aren't
    } out for { $to } yet.

## What else to take: a heading in capitals, and ticks
beside-takes = WHAT ELSE TO TAKE FROM { $from }
beside-take-own = Game settings and server list
beside-take-mods = Mod settings
# $n: how many there are.
beside-take-packs = Resource packs and shaders: { $n }
beside-take-marks = Maps, waypoints and schematics from mods

## Three cards with a number over each word: what becomes of the mods
beside-down = to download
    .about = have versions for { $to }
beside-keep = to copy
    .about = will most likely run
beside-gone = left out
    .about = not out for { $to } yet
# Under the first two cards: the mods' names.
beside-names = { $names }.
# Under the third one. $n: how many.
beside-gone-names = { $names }. { $n ->
        [1] It stays
       *[other] They stay
    } in { $from }.
beside-wait = Wait for them: “{ main-nav-home }” will show when they're out

## By the buttons. $need, $free, $lack: sizes
beside-room = All of it takes up to { $need }, { $free } free on the disk
beside-short = All of it takes up to { $need }, the disk is short of { $lack }. Untick what you don't need, or free up space.
# For a game of Prism Launcher, which may stay open.
beside-close-game = Close the game before this.

## While it goes and in the log
# What is copied besides the worlds, in quotes after "copying".
beside-rest = mods and settings
beside-carried = Everything ticked is copied from { $version }

## The window when it is done
beside-made = Minecraft { $to } is installed alongside { $from }
# $name: the new installation's name.
beside-made-official = The Minecraft launcher now has the installation “{ $name }”. It will download the game itself the first time you press “Play”.
# $launcher: "Prism Launcher".
beside-made-theirs = { $launcher } now has the instance “{ $name }”. It will download the game itself at the first start.
# $own: "yes" with the player's settings of the game.
beside-made-mods = It has { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }{ $own ->
        [yes] {" "}and your game settings.
       *[no] .
    }
# $names: the worlds in quotes.
beside-made-worlds = { $n ->
        [1] The world { $names } is copied.
       *[other] The worlds { $names } are copied.
    }
beside-made-old = { $from } hasn't changed: the same mods, settings and worlds.
beside-made-failed = { $n ->
        [one] { $n } mod didn't download
       *[other] { $n } mods didn't download
    }. Get the rest in “{ queue-title }” with “{ ui-retry }”.
# $wait: "yes" when they are waited for.
beside-made-gone = Not out for { $to } yet: { $names }. The new game doesn't have { $n ->
        [1] it
       *[other] them
    }{ $wait ->
        [yes] ; “{ main-nav-home }” will show when { $n ->
            [1] it's out.
           *[other] they're out.
        }
       *[no] .
    }
beside-made-now = Modivi is showing { $from } now. You can switch any time: click the game's name on “{ main-nav-home }”.
beside-made-open = Open { $to } in Modivi
beside-made-stay = Stay in { $from }

## The new game taken away
# $launcher: "Prism Launcher".
beside-remove-theirs = The instance will leave { $launcher }: its mods, settings and worlds move into Modivi's backups. Nothing is deleted, and you can bring it back in “{ history-title }”.
# An orange box with the worlds and when each was played.
beside-played = These worlds have been played there
    .about = They go away with the folder. { $from } keeps the earlier worlds, without what was built in the new game.
