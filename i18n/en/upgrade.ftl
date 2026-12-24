
upgrade-loading = Finding out which game versions are out…

upgrade-error = Couldn't get the list of versions: { $error }


upgrade-newest = You already have the newest game version ({ $version }), so there's nothing to check.

upgrade-target = New version:

upgrade-check = Check

upgrade-snapshots = show test versions

upgrade-snapshots-tip = Snapshots and pre-releases: they come out before the real version

upgrade-ok = You can switch to { $version }

upgrade-ok-text = { $out } { $out ->
        [one] mod
       *[other] mods
    } already { $out ->
        [one] has a version
       *[other] have versions
    } for it{ $likely ->
        [0] {""}
        [one] , and one more will most likely start anyway
       *[other] , and the other { $likely } will most likely start anyway
    }.

# In place of it when there are no mods.
upgrade-ok-none = There are no mods in this game, so there is nothing to check.
upgrade-wait = Not all mods are ready for Minecraft { $version }

upgrade-wait-text = { $out } of { $all } are out already{ $likely ->
        [0] {""}
       *[other] , and { $likely } more will most likely start anyway
    }. { $wait } { $wait ->
        [one] mod
       *[other] mods
    } won't start yet: you can wait, or switch without { $wait ->
        [one] it
       *[other] them
    } and I'll turn { $wait ->
        [one] it
       *[other] them
    } off.

upgrade-go-title = Switch to { $version }

upgrade-go-about = I'll update what's already out, turn off what won't start there and switch the launcher. I'll show you first and ask; you can undo it with one button.

upgrade-go-no-loader = { $loader } for { $version } isn't out yet, so you can't switch yet.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Modivi switches only games with Fabric or Quilt with one button, and this one has no mod loader. Just choose { $version } in the launcher.
upgrade-go-only-fabric-quilt = I can only switch with one button from Fabric and Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = This version of the game seems to have been set up by hand. I won't switch it myself: what was added to it would be lost. The { $loader } installer adds a new version beside it in the launcher, and this one stays.
# In place of the button that moves the game, for a game of another launcher. $launcher: its name.
upgrade-go-theirs = { $launcher } changes the version of this game, in the instance's settings. Then you can update the mods for the new version here. A new one alongside is also made there.

# A game of Prism Launcher: in place of the move. $launcher: its name; $version: the new game version.
upgrade-go-prism = The version of this instance is changed in { $launcher } itself. But Modivi can install a new one alongside, with { $version } and your mods.
# The button; it asks first.
upgrade-go-beside = { beside-way }…
upgrade-go = Switch to { $version }…

upgrade-bar-tip = Green are out already, blue will most likely start, orange won't yet, gray are unknown

upgrade-library = library
# After a mod's name: it is out itself, but not the mod or library it needs.
upgrade-held = needs { $library }, which is not out yet

upgrade-version = version { $version }

upgrade-packs = Resource packs: new versions are out for { $ok } of { $all } (packs often work without an update).

upgrade-shaders = Shaders: new versions are out for { $ok } of { $all } (packs often work without an update).

upgrade-ready-out = out already
    .sub = have versions for it
    .about = Out already: they have their own versions for the new version

upgrade-ready-likely = most likely
    .sub = will start anyway
    .about = Will most likely start: the author hasn't forbidden new versions, but it's not certain

upgrade-ready-not-yet = not yet
    .sub = won't start yet
    .about = Not out yet: they won't start until new versions come out, so we wait

upgrade-ready-unknown = unknown
    .sub = not on Modrinth
    .about = Unknown: they aren't on Modrinth, so check the author's website

upgrade-switch = Switch to Minecraft { $mc }?
    .ok = Switch to { $mc }

upgrade-switch-test = This is a test version of the game: it can have bugs, and mods for it come out rarely.

upgrade-switch-worlds = In { $place } there are things from mods that don't exist for { $mc } yet. Don't go in there in the new version until those mods come out, or their things will be gone forever.

upgrade-switch-up = Update
    .card = to update
    .short = have versions for it
    .about = I'll download versions made for { $mc } from Modrinth. The old files go to the backup.

upgrade-switch-keep = Keep
    .card = to keep
    .short = will most likely start
    .about = I won't touch these mods, and each one says why. They will most likely start anyway, but it's not certain.

upgrade-switch-off = Turn off
    .card = to turn off
    .short = won't start yet
    .about = There are no new versions yet, and the old ones won't start in the new game. The files stay: turn them on when new versions come out. If you untick a mod, it stays on, and the game will most likely not start with it.

upgrade-switch-kept = { $name } — { $why }
# A mod switched off though it is out: what it needs ($library) is not.
upgrade-switch-held = { $name } — needs { $library }, which is not out yet
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — new mod, these don’t work without it: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Not fully checked, part of the file couldn't be read ahead of time: { $names }

upgrade-step-worlds =
    I'll copy
    the worlds
    .tip = Before the switch I'll copy the ticked worlds. If even one copy fails, the switch won't start.
upgrade-step-loader =
    { $name } { $loader }
    for { $mc }
    .tip = I'll install the mod loader for the new version and switch your launcher installation to it. Memory and its other settings stay.

upgrade-step-mods =
    Update and
    turn off mods
    .tip = I download new versions only from Modrinth and check them. I delete nothing: old files go to the backup, and turned-off ones stay in the folder.

upgrade-step-play =
    “Play”: the launcher
    downloads the game
    .tip = The launcher downloads the game { $mc } itself when you click “Play”. It takes a few minutes.

upgrade-step-undo =
    Change your mind?
    “Undo”
    .tip = Everything comes back with one button in “{ history-title }”. Worlds you already opened in the new version come back from the copies made before the switch.

upgrade-window-how = HOW IT WILL GO

upgrade-window-mods = WHAT HAPPENS TO MODS


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
