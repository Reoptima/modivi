main-logo-tip = Modivi comes from the Latin modus vivendi, “a way of getting along together”: so that mods get along with each other

main-help-tip = How to use the program: a short tour

main-lang-tip = Language

main-tagline = keeps Minecraft mods and worlds in order

main-game = Game
    .none = Not found
    .tip = The installation whose mods Modivi checks. Usually the one you played last.
    .tip-others = Which installation to check: from the Minecraft Launcher or from another launcher.

main-game-instance = { $name } ({ $launcher })

main-play = Play
    .open = Game is open

main-play-running = The game is already open

main-play-lost = I'll open { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] the Minecraft Launcher
    }. But don't go into { $place } yet: you played there with “{ $name }”, and now it's gone, so everything from it will be lost there. To fix it, look at the “My game” page.

main-play-errors = I'll open { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] the Minecraft Launcher
    }. But first fix { $n } { $n ->
        [one] error
       *[other] errors
    } on the “My game” page: the game may not start because of { $n ->
        [one] it
       *[other] them
    }.

main-play-ready = { $launcher ->
        [prism] I'll open Prism Launcher — start the instance “{ $game }” there
        [modrinth] I'll open Modrinth App — start the instance “{ $game }” there
        [curseforge] I'll open CurseForge App — start the instance “{ $game }” there
        [atlauncher] I'll open ATLauncher — start the instance “{ $game }” there
       *[official] I'll open the Minecraft Launcher. Click “Play” there
    }

main-launcher-opening = Opening { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] the Minecraft Launcher
    }…

main-launcher-failed = Couldn't open { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] the Minecraft Launcher
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] The Minecraft Launcher
    } wasn't found on this computer. Open it yourself.

main-refresh = Check again
    .tip = Look at the files and updates again

main-checked = { $n ->
        [0] Nothing to check yet
        [one] Checked { $n } file in { $whole }.{ $tenths } s
       *[other] Checked { $n } files in { $whole }.{ $tenths } s
    }

main-offline = No connection to Modrinth, so updates were not checked
main-offline-down = Modrinth is not working right now, so updates were not checked
main-offline-closed = Modrinth does not let this network in, so updates were not checked
main-offline-busy = Modrinth asks you to wait a minute, so updates were not checked
main-offline-old = Modrinth no longer answers this version of Modivi. Update Modivi
main-offline-clock = The computer's clock seems to be wrong, so updates were not checked
main-offline-swapped = Something is intercepting the connection to Modrinth (an antivirus, a school or work network), so updates were not checked
main-offline-remembered = The mods are shown as Modrinth knew them { $ago }.

main-nav-home = My game

main-nav-build = My mods

main-nav-catalog = Find something new

main-nav-crashes = Crashes

main-nav-more = More

main-running = The game is open right now
    .text = You can install and update: everything goes in once you close the game.

main-loading = Looking at what you have installed…

main-loader = Update { $loader } to { $version }?
    .ok = Update
    .note = I'll do the same as the { $name } installer: add the new version and switch your installation in the launcher to it. Your mods stay where they are.
    .note-own = I'll replace only the parts of { $name } in this version's file; the rest of it stays as it was. Every installation that starts this version gets the new loader. Your mods stay where they are.

main-memory = Give the game { $gb } GB of memory?
    .ok = Set it
    .note = In your Minecraft Launcher installation I'll change only the memory (in “[JVM Arguments](term-jvm-args)”, the number after -Xmx). Everything else stays as it was.

main-close-launcher = Close the Minecraft Launcher before this, or it may overwrite its own settings. You can undo everything in “{ history-title }”.

main-update-files = { $kind ->
        [mods] Update { $n } { $n ->
            [one] mod
           *[other] mods
        }?
        [packs] Update { $n } { $n ->
            [one] resource pack
           *[other] resource packs
        }?
        [shaders] Update { $n } { $n ->
            [one] shader
           *[other] shaders
        }?
        [datapacks] Update { $n } { $n ->
            [one] data pack
           *[other] data packs
        }?
       *[files] Update { $n } { $n ->
            [one] file
           *[other] files
        }?
    }
    .ok = Update
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Before replacing the file, Modivi will check the download and your enabled mods. If there is a new conflict or the check cannot finish, your mod will stay as it is.
main-back-files = { $n ->
        [1] Go back to the old version?
       *[other] Go back to the old versions of { $n } files?
    }
    .ok = Go back

main-remove-files = Remove { $n } { $n ->
        [one] file
       *[other] files
    }?
    .ok = Remove

main-remove-some = Remove the selected ones ({ $n })?

main-off-files = Turn off { $n } { $n ->
        [one] file
       *[other] files
    }?
    .ok = Turn off anyway

main-needed-by = These need “{ $name }”: { $users }. Without it they will stop working.

main-worlds-risk = You played with “{ $name }” in { $place }. If you go in without it, everything from it there (buildings, items, creatures) will be gone forever. As long as you don't go in, nothing is lost, and you can bring the mod back.

main-update-line = { $name }: from { $from } to { $to }
# Several kinds of change at once ("Fix everything"): each one is a ticked line under it. $n: how many changes.
main-changes = Make { $n } { $n ->
        [one] change
       *[other] changes
    }?
    .ok = Make changes
main-group-off = Modivi can't fix these itself — you can turn them off
main-changes-left = { $n ->
        [one] { $n } more problem has no button: on “{ main-nav-home }”, the problem itself says what to do.
       *[other] { $n } more problems have no button: on “{ main-nav-home }”, each one says what to do.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Remove “{ $name }” ({ $file })
main-change-off = Turn off “{ $name }”
main-change-on = Turn on “{ $name }”
# $to: the new version (may end with a mark like " (beta)").
main-change-update = Update “{ $name }” to { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Change settings file { $file }
main-change-other = Another fix

main-switch-stopped = I didn't touch the mods: the launcher stayed on the old game version

main-failed-error = Couldn't do it: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = mods { $mods }, libraries { $libraries }, resource packs { $packs }, shaders { $shaders }, data packs { $datapacks }, on Modrinth { $known }

main-check-offline = Modrinth is not available: { $error }

main-check-error = ERROR

main-check-warning = WARNING

main-check-info = INFO

main-check-update = UPDATE

main-check-crash = CRASH

main-check-page = Mod page: { $url }
main-check-site = { $loader } site: { $url }

main-check-not-in-all = not included in “Update all”

main-check-came-back = it disappeared before and came back

main-check-quiet = it did not come back: calm games after it { $n }

main-check-suspects = suspects: { $names }

main-check-changed = changed since the game { $game }: { $list }

main-check-unchanged = changed since the game { $game }: nothing

main-check-button = button

main-task-install = Install { $name }
main-task-installs = Install { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-updates = Update { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-undo = Undo
main-task-changes = { $n } { $n ->
    [one] change
   *[other] changes
}
main-why-version = This was for game { $was }, but now { $now } is installed. Check the mod list: updates for the new version will be there.

main-play-after = I'll install what's in the queue first, then open the launcher myself.
main-play-after-set = The game will open by itself once everything is in. Click again and I won't open it.
main-game-named = Installation: { $game }
main-why-needed = “{ $name }” is now needed by: { $users }. If you still want to remove it, press “{ pages-remove }” in the mod list again.

main-task-new-install = Create installation “{ $name }”

main-why-copies-before = The world was not copied before this, so I changed nothing after it.
main-why-undo-before = The change before this one didn't go back completely, so I'm not touching the rest, or the files would get mixed up. Not put back: { $n } { $n ->
        [one] change
       *[other] changes
    }. You can undo them again in “{ history-title }”.

main-task-key = Change a key binding

main-task-distance = Change render and simulation distances

main-task-move = Switch to Minecraft { $mc }
main-task-copy-world = Copy of the world “{ $name }”
main-task-world-back = World “{ $name }” from a copy
main-worlds-stopped = I didn't put the worlds back from their copies: everything else has to go back first
