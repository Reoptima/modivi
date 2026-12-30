## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Can be updated
# While it is not checked which of them go in.
updating-list = Updates
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Needed along with it
       *[other] Needed along with them
    }
updating-held = Can't be updated because of a conflict
updating-stuck = { $what ->
        [new] Can't be installed right now
       *[old] Can't be updated right now
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Came out { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } to { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = together with: { $names }
updating-refuses = doesn't work with “{ $name }” { $version }
updating-refused = “{ $name }” { $version } doesn't work with this version
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] “{ $name }” { $version } uses parts of this mod that this version does not have
       *[0] “{ $name }” { $version } uses parts of this mod that this version does not have, so it may not work properly
    }
updating-needs = { $what ->
        [new] needs “{ $name }”, which can't be installed right now
       *[old] needs the new version of “{ $name }”
    }
# Under a new mod that is here already.
updating-twice = already installed: “{ $name }” { $version }
updating-unread = Not checked: couldn't read the file
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Not fully checked: part of the file couldn't be read ahead of time
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Not fully checked: it needs “{ $name }”, which wasn't read completely
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] resource pack
        [shader] shader
       *[datapack] data pack
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = new mod, needed for: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Install { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = You don't have this mod yet. Its description didn't load.
# Over it: a mod that is not here yet.
updating-about = What this mod is: { $name }
# The title when not one can be updated.
updating-none = Can't update right now
updating-checking = { $what ->
        [new] Checking whether this works with your other mods…
       *[old] Checking what can be updated together…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Couldn't check whether this works with your other mods: { $error }
       *[old] Couldn't check what can be updated: { $error }
    }
updating-fine = { $what ->
        [new] I checked: going by what the mods themselves say, nothing will break.
       *[old] I checked: going by what the mods themselves say, nothing will break after the update.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] If you install everything ticked, the game won't start: the mods themselves say so.
       *[old] If you update everything ticked, the game won't start: the mods themselves say so.
    }
# $errors: what went wrong, several joined.
updating-not-read = Couldn't read all the files: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Once the files are downloaded, I'll check them completely. If I find a problem, I won't replace anything and will tell you about it.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Also needed: { $names }. Without { $n ->
        [1] it
       *[other] them
    }, what you picked can't be updated, so { $n ->
        [1] it is
       *[other] they are
    } already ticked.
updating-said-on = { $what ->
        [new] Also ticked: { $names }. “{ $name }” can only be installed together with { $n ->
                [1] it
               *[other] them
            }.
       *[old] Also ticked: { $names }. “{ $name }” can only be updated together with { $n ->
                [1] it
               *[other] them
            }.
    }
updating-said-off = Also unticked: { $names }. Without the new version of “{ $name }”, { $n ->
        [1] it
       *[other] they
    } can't be updated.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Also ticked: { $names }. “{ $name }” is only needed together with that.
updating-said-without = { $what ->
        [new] Without the tick at “{ $name }” these can't be installed: { $names }. They are unticked too.
       *[old] Without “{ $name }” these can't be updated: { $names }. They are unticked too.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Also unticked: { $names }. It isn't needed without the rest.
# The card on the right. $n: how many updates.
updating-card = Can't be updated right now because of a conflict: { $n }
    .text = The new versions of these mods don't work with what you have installed. If you update even one of them, the game won't start. When versions without a conflict come out, I'll offer the update again.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Conflict with this mod:
       *[other] Conflict with these mods:
    }
# Under such a mod. $n: how many updates.
updating-holds = blocks updates: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] It has an alpha version, { $version }, that fits by its description.
       *[beta] It has a beta version, { $version }, that fits by its description.
    } I offer such versions if you choose them in “{ setup-title }” → “{ setup-channel-title }”.
updating-blocker-needed = Other mods need this one, so it can't be turned off
updating-blocker-both = { $what ->
        [new] This mod isn't the only one in the way
       *[old] This mod isn't the only one holding these updates back
    }
# The button beside it.
updating-off = Turn off and update { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = will be turned off
updating-keep = Keep it on
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Can't be updated right now: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Click a mod on the left to see what it is, or what's new in it, here.
       *[old] Click a name on the left to see what's new in it here.
    }
# At the bottom, beside the buttons.
updating-back = You can undo everything in “{ history-title }”
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = New mods
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = { $n ->
        [1] Updated along with it
       *[other] Updated along with them
    }
# Under one of them, small. $names: the mods that need it.
updating-wanted = the new version is needed for: { $names }
