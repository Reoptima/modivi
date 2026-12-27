pages-remove = Remove

pages-switch-on = Turn on
    .tip = Turn it on again. The file never went anywhere: it will simply work again.

pages-switch-off = Turn off
    .tip = Turn it off without deleting the file. Turn it back on with the same switch.

pages-other-versions = Other versions

pages-update = Update{ $tag }

pages-new-version-tip = New version: { $version }

pages-try-off-tip = I'll turn it off without deleting it. If the crash is gone, it was the reason. You can turn it back on with one button.

pages-pill-off = off

pages-pill-gone = removed from Modrinth

pages-pill-unknown = not from Modrinth

pages-opens-in-browser = Opens in your browser

pages-tab-mods = Mods

pages-tab-mods-about = Mods add new things to the game. Click a mod to open its page with pictures and a description.

pages-tab-libraries = Libraries

pages-tab-libraries-about = Libraries: they don't add anything themselves, but other mods don't work without them.

pages-tab-packs = Resource packs

pages-tab-packs-about = They change pictures and sounds. The ones turned on in the game right now have a green switch on the right.

pages-tab-shaders = Shaders

pages-tab-shaders-about = They make pretty light and shadows (you need the Iris mod). Only one can be on.

pages-tab-datapacks = Data packs

pages-tab-datapacks-about = They live inside worlds, and every world has its own. You turn them on in the game itself (when you create a world or with the /datapack command).

pages-tab-crashes-about = I look through crash reports: what broke, which mods are involved and what to try. Crashes that look the same are grouped together.

pages-tab-upgrade = New game version

pages-tab-upgrade-about = Planning to update Minecraft? Check ahead which mods are already out for the new version, and when you're ready, switch to it with one button.

pages-state-errors = The game may not start

pages-state-errors-text = I found { $n } { $n ->
        [one] problem
       *[other] problems
    }. { $how ->
        [all] { $n ->
            [one] It has a button on the right that fixes it.
           *[other] Each one has a button on the right that fixes it.
        }
        [off] Each one has a button on the right. What Modivi can't fix itself, the button turns off: the mod stays in place, and you can turn it back on.
       *[some] Where there's a button on the right, it fixes the problem. For the others, the problem itself says what to do.
    }

pages-state-crashed = The game crashed recently

pages-state-crashed-text = Look in “Crashes”: there's an explanation of what broke, who is involved and what to try.

pages-state-warns = Some things to fix

pages-state-warns-text = { $how ->
        [some] The game will most likely start, but a few things are better fixed.
       *[other] The game will most likely start, but a few things are better fixed: every problem below has a button.
    }
pages-off-tip = Modivi can't fix this itself. The mod gets turned off and its file stays in place: you can turn it back on with its switch in “{ main-nav-build }”.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Game not found
pages-state-missing-text = Choose a Minecraft version in your launcher and run it at least once.
pages-state-ok = Everything is ready to play

pages-state-ok-text = The game should start without surprises.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Plain Minecraft will start: the mods stay in their folder and won't work.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = No damaged files. Modivi doesn't know what mods for Minecraft 1.12 and older are missing: the mods themselves don't always say.

pages-home-play = Play

pages-home-play-anyway = Play anyway

pages-home-fix-all = Fix everything
    .tip = I'll apply the available fixes, skipping pinned mods and changes already in the queue.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Fix it

pages-home-crash-look = Look into the crash

pages-home-todo = What to do

pages-home-crash = The game crashed on { $when }
    .text = The explanation is ready: what broke and what to try.
    .button = Look into it

pages-ups-new = New versions are out: { $n }
    .text = Before updating, I'll check which of them work with your other mods.
    .button = Check and update
pages-ups-can = { $kind ->
        [mods] { $n ->
            [one] { $n } mod can be updated
           *[other] { $n } mods can be updated
        }
        [packs] { $n ->
            [one] { $n } resource pack can be updated
           *[other] { $n } resource packs can be updated
        }
        [shaders] { $n ->
            [one] { $n } shader can be updated
           *[other] { $n } shaders can be updated
        }
        [datapacks] { $n ->
            [one] { $n } data pack can be updated
           *[other] { $n } data packs can be updated
        }
       *[files] { $n ->
            [one] { $n } file can be updated
           *[other] { $n } files can be updated
        }
    }
    .text = { $held ->
        [0] Optional. Before updating, I'll show what's new.
        [one] { $held } more new version doesn't work with your other mods yet.
       *[other] { $held } more new versions don't work with your other mods yet.
    }
    .button = Update { $n }
pages-ups-held = New versions that don't fit yet: { $n }
    .text = They don't work with your other mods. When something new comes out, I'll check again.
    .button = Why?
    .tip = I'll show which mods are in the way and what you can do
pages-ups-look = View
pages-held = The new version doesn't fit yet
    .tip = Version { $version } doesn't work with your other mods. Click to see why.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $n } of { $all } { $all ->
        [one] update
       *[other] updates
    } selected
    .text = Before updating, I'll show what's new.
    .button = Update selected { $n }

pages-home-worlds = Your worlds
    .about = Each world remembers which mods it needs
    .folder = World folder: “{ $folder }”

pages-home-played = Played { $when }

pages-home-world-open = Edit / check
pages-home-world-ok = All mods are here
    .tip = All the mods this world was played with are installed and turned on.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Needs mods
    .tip = Don't go into this world without mods: everything from them will be lost there. First pick a game version with mods at the top.

pages-home-world-lacking = { $n } { $n ->
        [one] mod
       *[other] mods
    } missing
    .tip = Don't go into this world yet: everything from these mods will be lost there. Needed: { $names }. The button that fixes it is above, in “What to do”.

pages-home-last = { $what } — { $when }

pages-home-undo = Undo
    .tip = Put it back as it was. First I'll show what exactly will come back.

pages-home-history = Full history

pages-build-about = Everything installed in the game { $game }

pages-build-add = Add something new
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod from file…
    .tip = I'll install your own mod from a .jar file — say, one downloaded from the author's site. First I'll check it, and only then I'll ask. You can also drag the file into the window.
pages-build-file-pack = Resource pack from file…
    .tip = I'll install a resource pack from a .zip file — say, one downloaded from the author's site. Your file stays where it is. You can also drag the file into the window.
pages-build-file-shader = Shader from file…
    .tip = I'll install a shader from a .zip file — say, one downloaded from the author's site. Your file stays where it is. You can also drag the file into the window.

pages-show-updates-n = With updates · { $n }

pages-update-all = Update all { $n }
    .tip = I'll update the enabled files on this tab. I'll show what's new first.

pages-libraries-fold = Libraries · { $n }
    .show = Show
    .hide = Hide

pages-notes = Just so you know: you can leave these alone

pages-notes-hint = Tick what you want to remove: several at once is fine

pages-notes-unused = Unneeded libraries
    .count = { $n } unneeded { $n ->
        [one] library
       *[other] libraries
    }
    .why = They are for other mods, but none of your mods uses them right now. You can remove them.

pages-notes-unknown = Mods not from Modrinth
    .count = { $n } { $n ->
        [one] mod
       *[other] mods
    } not from Modrinth
    .why = Did you download them yourself, from CurseForge, GitHub or the author's website? Then it's fine. If you don't remember where, better remove them.

pages-notes-old = Not updated for a long time
    .count = { $n } not updated for a long time
    .why = As long as they work, all is well. If one stops working, the “{ care-similar }” button helps you find a replacement.

pages-notes-rest = Everything else
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] note
           *[other] notes
        }
       *[no] and { $n } more
    }

pages-notes-years = More than { $years ->
        [1] a year
       *[other] { $years } years
    } ago

pages-notes-archived = Its authors no longer develop it

pages-notes-folder = The folder “{ $folder }” inside the folder “{ $mods }”
    .why = It has { $n } { $n ->
        [one] mod
       *[other] mods
    } in it: the game doesn't load mods from folders inside

pages-notes-loader = { $loader } { $version } is out
    .why = You have { $have }.{ $how ->
        [launcher] {" "}{ $launcher } installs it: you can update it in the instance's settings.
        [own] {" "}This version of the game seems to have been set up by hand, so Modivi doesn't change it: the installer puts a new one beside it, without what was added here.
       *[here] {""}
    } You don't have to update, but some new mods need it

pages-notes-format = { $kind ->
        [data] A data pack of the world “{ $world }” for a different version of the game: it may not work. It's turned off now
       *[pack] For a different version of the game: some pictures may look wrong. It's turned off now
    }

pages-notes-over = Replaces { $n } { $n ->
        [one] picture
       *[other] pictures
    } from “{ $other }”. That's fine, it's how packs work

pages-notes-server = Only for servers: it does nothing in the normal game
# A mod whose author, or the other mod's ($other), advises against having both; the loader only warns of it.
pages-notes-clash = May not work well together with “{ $other }”: the author of one of them says so
# A text or a file of the system's own in a folder of the game's ($folder: scan-folder-mods and the like).
pages-notes-stray = It's in the “{ $folder }” folder. The game doesn't need it, and it does no harm
# A resource pack on the game's list whose file is not there.
pages-notes-gone = Turned on in the game, but its file is missing. The game will take it off its list when it starts

pages-notes-similar-tip = I'll open the mod's page at the mods similar to it

pages-remove-tip = { $n ->
    [1] The file won't be deleted: you can put it back in “{ history-title }”
   *[other] The files won't be deleted: you can put them back in “{ history-title }”
}

pages-issue-mod-page = Mod website

pages-issue-mod-page-tip = I'll open the website listed in the mod's own file in your browser:
    { $url }

pages-issue-loader-site = { $loader } site

pages-issue-loader-site-tip = I'll open the { $loader } site in your browser. Download the installer there, run it and choose { $place ->
        [server] { common-install-server }, then this server's folder. The installer will warn that it isn't empty: that's fine
       *[game] { common-install-client }
    }. Your mods stay where they are.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = I'll open the { $loader } site in your browser. Download the installer there and run it: the new version appears in the launcher beside this one. Your mods stay where they are.
    { $url }

pages-search-hint = { $tab ->
    [packs] Search resource packs ({ $keys })
    [shaders] Search shaders ({ $keys })
    [datapacks] Search data packs ({ $keys })
   *[mods] Search mods ({ $keys })
}
pages-found = Showing { $shown } of { $all }
pages-found-layout = Showing { $shown } of { $all }. Looks like another keyboard layout was on: searching for “{ $query }”.

pages-show-all = All

pages-show-updates = With updates

pages-show-off = Turned off

pages-show-unknown = Not from Modrinth

pages-mismatch = One mod requires another Minecraft version.
pages-clash = Two mods don't work together.
pages-separate = A regular update. The problem with { $name } will remain.
pages-problems = With problems
pages-no-problems = No problems found
pages-sort-problems = Problems first
pages-review = Review
pages-later = Can wait
pages-sort-name = By name

pages-sort-newest = Newest first

pages-sort-biggest = Biggest first
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Show as

pages-view-list = Just a list

pages-view-series = Series and add-ons

pages-view-authors = By author

pages-view-categories = By category

pages-bulk-hint = — tick some to turn on, turn off or update several at once

pages-bulk-update = Update ({ $n })

pages-empty-none = { $tab ->
    [packs] No resource packs yet
    [shaders] No shaders yet
    [datapacks] No data packs yet
   *[mods] No mods yet
}
pages-empty-find = { $tab ->
    [packs] Find resource packs
    [shaders] Find shaders
    [datapacks] Find data packs
   *[mods] Find mods
}
pages-empty-found = { $tab ->
    [packs] No resource packs match “{ $query }”
    [shaders] No shaders match “{ $query }”
    [datapacks] No data packs match “{ $query }”
   *[mods] No mods match “{ $query }”
}
    .text = Check the spelling, or look for something new on Modrinth.
pages-empty-found-in = { $tab ->
    [packs] No resource packs in “{ $filter }” match “{ $query }”
    [shaders] No shaders in “{ $filter }” match “{ $query }”
    [datapacks] No data packs in “{ $filter }” match “{ $query }”
   *[mods] No mods in “{ $filter }” match “{ $query }”
}
pages-empty-show = { $show ->
    [updates] No updates: everything here is up to date
    [off] Nothing is turned off: everything here is on
   *[unknown] Everything here is on Modrinth
}
pages-empty-show-all = Show all
pages-empty-all = { $tab ->
    [packs] Search all resource packs ({ $n })
    [shaders] Search all shaders ({ $n })
    [datapacks] Search all data packs ({ $n })
   *[mods] Search all mods ({ $n })
}
pages-empty-clear = Clear search
pages-empty-catalog = Search Modrinth for “{ $query }”

pages-group-world = World “{ $name }”

pages-group-series = Series “{ $name }”

pages-group-addons = “{ $name }” and add-ons

pages-group-other-authors = Other authors

pages-group-no-category = No category

pages-group-alone = On their own

pages-row-spare = extra copy: version { $version } is installed next to it, and the game will only use one
pages-row-not-mod = doesn't look like a mod — the game won't load it
pages-row-not-mod-why = doesn't look like a mod — the game won't load it ({ $why })

pages-row-unused = no mod needs it right now

pages-row-needed = needed for: { $names }

pages-row-remove-tip = I'll move it to the backup, and you can put it back in “{ history-title }”
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = No crashes

pages-crashes-none-text = If the game crashes, you'll see here what broke, which mods are involved and what to try.

pages-crashes-calm = All calm now

pages-crashes-calm-text = The latest crashes haven't come back. Below is what happened then, just in case.

pages-crashes-fresh = The game crashed recently: { $n } { $n ->
        [one] cause
       *[other] causes
    }

pages-crashes-fresh-text = Crashes that look the same are grouped together. For each one: what broke, which mods are involved and what to try.

pages-crashes-old = Old crashes that didn't come back ({ $n })
pages-crashes-new = The game crashed. What broke and what to try is in “{ main-nav-crashes }”.
pages-crashes-new-startup = The game didn't start. Why, and what to do, is in “{ main-nav-crashes }”.

pages-crash-report = The game crashed{ $n ->
        [1] {""}
        [one] {" "}{ $n } time
       *[other] {" "}{ $n } times
    }

pages-crash-startup = The game didn't start{ $n ->
        [1] {""}
        [one] {" "}{ $n } time
       *[other] {" "}{ $n } times
    }

pages-crash-driver = The graphics card driver crashed{ $n ->
        [1] {""}
        [one] {" "}{ $n } time
       *[other] {" "}{ $n } times
    }

pages-crash-memory-out = The computer ran out of memory{ $n ->
        [1] {""}
        [one] {" "}{ $n } time
       *[other] {" "}{ $n } times
    }

pages-crash-open-log = Open the log

pages-crash-open-report = Open the report

pages-crash-open-tip = Opens in Notepad

pages-crash-open-gz-tip = I'll show the file in its folder: it is compressed

pages-crash-where = Where it broke: { $kind ->
        [block] block
        [mob] mob
        [item] item
       *[picture] picture
    } “{ $name }”

pages-crash-suspects = Who is involved

pages-crash-pack = resource pack: it changes the thing the game broke on, and it was turned on then

pages-crash-pack-off-tip = I'll turn the pack off in the game's settings. You can turn it back on with one button.

pages-crash-calm = After that you played { $n } more { $n ->
        [one] time
       *[other] times
    }, and the crash didn't come back.

pages-crash-after = The crashes began after the changes { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}and { $rest } more
    }. If everything worked before them, put it back as it was.

pages-crash-undo = Put it back as it was

pages-crash-changed-since = You've changed mods since this crash ({ $ago }). Start the game and check whether it still happens.

pages-crash-later = The game has started since then, but you haven't yet had a game where you went into a world and left calmly. When you do, this crash will move to the old ones.

pages-crash-came-back = This crash went away before and then came back.

pages-crash-details = Details
pages-crash-hide = Hide from Home
pages-crash-show = Show on Home
pages-crash-started = The game has started successfully since then.

pages-crash-shaders = Shaders during the crashes: { $list }

pages-crash-shaders-off = off

pages-crash-memory = The game had up to { $memory } of memory

pages-crash-mib = MB

pages-crash-times = When: { $list }

pages-changed-none = Since the last game without a crash ({ $calm }), mods and resource packs haven't changed.

pages-changed-head = What changed since the last game without a crash ({ $calm })

pages-changed-pack-on = Resource pack “{ $name }” turned on

pages-changed-pack-off = Resource pack “{ $name }” turned off

pages-changed-added-mod = Mod “{ $name }” { $version } added

pages-changed-added-library = Library “{ $name }” { $version } added

pages-changed-removed-mod = Mod “{ $name }” removed

pages-changed-removed-library = Library “{ $name }” removed

pages-changed-version = “{ $name }”: it was version { $then }, now it's { $now }

pages-changed-suspect = it's also involved in the crash

pages-changed-versions-tip = You can go back to the earlier version { $version }

pages-changed-more = and { $n } more { $n ->
        [one] change
       *[other] changes
    }

pages-tip-memory = Set { $gb } GB

pages-tip-memory-tip = I'll change the memory in your launcher installation. You can undo it in “{ history-title }”.

pages-tip-copy-path = Copy the path

pages-tip-copied = Copied

pages-tip-graphics = Graphics settings

pages-tip-graphics-tip = Opens the Windows graphics settings

pages-tip-versions-tip = Install a different version of this mod

pages-tip-cleanup-tip = See what takes up space, and delete old things

pages-why-named = the mod loader named it

pages-why-owner = { $kind ->
        [block] it's its block
        [mob] it's its mob
        [item] it's its item
        [picture] it's its picture
       *[other] it's its thing
    }

pages-why-code = its code was running at the moment of the error

pages-why-mixin = it hooked its code into the game right where it broke

pages-why-engine = almost all errors pass through it, and it is rarely to blame

pages-why-gone = it isn't installed now

pages-why-updated = updated since then: it was { $then }, now it's { $now }

pages-authors-looking = Looking up whether the mod's authors know about this error…

pages-authors-search = Search the mod's authors' reports

pages-authors-search-tip = I'll look for similar error reports on the mod's GitHub page

pages-authors-error = Couldn't search the authors' reports: { $error }

pages-authors-none = I didn't find any similar reports from the mod's authors.

pages-authors-open = Open the mod's issues page

pages-authors-open-tip = You can tell the authors about the crash there

pages-authors-known = The mod's authors know about this error

pages-authors-alike = The mod's authors have something similar, so this may be it

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] not fixed yet
        [fixed] marked as fixed: a new version of the mod will help
       *[closed] closed without a fix
    } · updated { $when }

pages-settings-mod-tip = This mod's settings — the same as in the mod itself

pages-settings-shader-tip = This shader's settings — the same as in Iris

pages-one-shader = Select one shader. Only one can run at a time.

pages-fix-wait = The fixes are already queued or the mod versions are pinned.
