history-title = What Modivi changed
history-hint = Every change can be undone: the old files wait in copies.
history-reading = Reading what changed…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = There are no changes to undo here yet.

history-total = The copies take { $size }

history-free = Free up space…
    .tip = Opens “Disk space”: there you can delete all copies older than a month at once
history-folder = Open the folder with copies


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = shares files with the entry from { $when } — they take room only once

history-what-exactly = What exactly: { $n } { $n ->
        [one] file
       *[other] files
    }
history-old = an old entry: removed files come back, but new versions stay, and the “My game” page will point out anything extra later
history-ai = Made by the AI app
history-undo = Put it back as it was

history-delete-tip = Delete the copy for good. This change can't be undone after that.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Delete the copy for good: { $what }


history-step-on = turned on { $file }
history-step-off = turned off { $file }
history-step-replaced = replaced { $file }

history-step-swapped = { $old }, replaced by { $new }
history-step-removed = removed { $file }
history-step-added = added { $file }



history-files = { $act ->
        [updated] Updated
        [added] Installed
        [removed] Removed
        [off] Turned off
        [on] Turned on
       *[changed] Changed
    }: { $what }

history-trim = World “{ $world }” trimmed

history-settings = Mod settings changed: { $n } { $n ->
        [one] file
       *[other] files
    }
history-options = Game settings changed
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Changed { $what }
history-launcher = Game installation in the launcher changed

history-world = { $act ->
        [added] World “{ $name }” added
        [removed] World “{ $name }” removed
       *[changed] World “{ $name }” put back from a copy
    }

history-mixed = Changed { $n } { $n ->
        [one] file
       *[other] files
    }: { $parts }

history-undone = Put back as it was: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] resource pack
           *[other] resource packs
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] data pack
           *[other] data packs
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] resource pack
           *[other] resource packs
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] data pack
           *[other] data packs
        }
    } — { $names }

history-what-file = { $kind ->
        [mod] mod
        [pack] resource pack
        [shader] shader
        [plugin] plugin
       *[datapack] data pack
    } “{ $name }”

history-what-settings = mod settings: { $n } { $n ->
        [one] file
       *[other] files
    }
history-what-options = game settings
history-what-launcher = game installation in the launcher

history-what-world = world “{ $name }”

history-what-mixed = { $n } { $n ->
        [one] file
       *[other] files
    }: { $parts }

history-part-mods = mods
history-part-packs = resource packs
history-part-shaders = shaders
history-part-datapacks = data packs
history-part-plugins = plugins
history-part-worlds = worlds
history-part-settings = mod settings
history-part-options = game settings
history-part-launcher = launcher
history-part-other = other files



history-undo-what = { $what } — { $ago }
history-undo-note = Files that appeared after this change won't be deleted: they go into a copy too, and that can be undone.



history-delete-ask = Delete the copy for good — { $size }?
    .text = The mods, worlds and settings themselves won't change. But this change can't be undone anymore.
history-delete-shared = Delete the copy for good — frees { $size }?
    .text = Some of its files are also in the entry from { $when }: they stay there, and that entry can still be undone. The mods, worlds and settings themselves won't change, but this change can't be undone anymore.
history-delete-go = { common-delete-forever }

history-unfinished = not finished: Modivi was closed in the middle of the changes. “{ history-undo }” also removes what had already gone in.

history-bulk-hint = — tick some to put several back at once or delete their backups

history-bulk-undo = Put back as it was ({ $n })
    .tip = Put the ticked changes back one by one, the newest first

history-bulk-delete = Delete backups ({ $n })
    .tip = Delete the backups of the ticked changes for good. These changes can't be undone after that.

history-undo-many = Put { $n } { $n ->
        [one] change
       *[other] changes
    } back as they were?
    .note = They go back one by one, the newest first. If one doesn't go back completely, I won't touch the rest, so the files don't get mixed up. Files that appeared after these changes won't be deleted: they go into backups too.

history-undo-task = Put back as it was: { $what }

history-delete-many = Delete the backups of { $n } { $n ->
        [one] change
       *[other] changes
    } for good — { $size } freed?
    .text = Your mods, worlds and settings stay as they are. But these changes can't be undone after that.
    .shared = Some of their files are also in other entries: they stay there, and those entries can still be undone. Your mods, worlds and settings stay as they are, but these changes can't be undone after that.

history-newer-change = Some of these files changed again later. Restoring only the older copy can leave two versions in the game.

history-instance-limit = The installation will disappear from Modrinth App. Undoing again restores only files.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } from { $from } to { $to }
# The game's memory in GB, before and after.
history-said-memory = game memory from { $from } to { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = settings of { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = settings of { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = game settings — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Simulation distance
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Earlier versions put back: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Why: { $why }
