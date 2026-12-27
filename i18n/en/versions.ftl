versions-title = Versions of “{ $name }”

versions-hint = Click a version to see what's new in it. If the new one has bugs, you can go back to the previous one.
    .new = Click a version to see what's new in it. “Recommended” is the one the “{ catalog-install }” button puts in.

versions-changes = Changes in { $version }
versions-author = From the author's notes
versions-pending = Before replacing the file, Modivi will check it and your enabled mods.
versions-choose = Choose { $version }…
versions-loading = Finding out which versions there are…

versions-failed = Couldn't get the versions: { $error }

versions-none = Modrinth has no versions for your game.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Some mods may not work with the older version even if the check finds no problems.
versions-unknown-file = Could not verify “{ $name }” with Modrinth. The mod cannot be replaced without this check.
versions-unchecked = Could not confirm compatibility. Check your connection to Modrinth, game version, mod variant and update channel. The file was not replaced.
versions-changed = The game or its files changed. Scan again and pick the version again.
versions-requires = { $what ->
        [version] “{ $name }” needs exactly version { $version } of the mod “{ $mod }”.
        [other] “{ $name }” needs a certain version of the mod “{ $mod }”. Couldn't find out which one.
        [mod] “{ $name }” needs the mod “{ $mod }”, and it is not among the enabled ones.
       *[nothing] “{ $name }” needs one more mod from Modrinth. Couldn't find out its name.
    }

versions-newer = Newer than yours · { $n }

versions-now = Installed now

versions-older = Older

versions-beta = beta
    .tip = A test version: the author is still checking it, and it may have bugs.

versions-alpha = alpha
    .tip = An early test version: the author has only started checking it, and it may often have bugs.

versions-row = { $version }{ $tag }, { $date }

versions-brings = What's new if you update to { $version }

versions-takes = What goes away if you go back to { $version }

versions-own = What's new in { $version }

versions-is-now = This version is installed now

versions-update = Update to { $version }

versions-back = Go back to { $version }…
    .tip = The one installed now goes to the backup, and you can put it back in “{ history-title }”

versions-pin = Pin it, so that “Update all” leaves it alone

versions-all = For your game

versions-variants = { $n } { $n ->
        [one] variant
       *[other] variants
    }

versions-advised = recommended

versions-variant = Variant
    .pick = This version comes in several files. Pick the one to install: Modivi can't know which one you need.
    .switch = Install the “{ $variant }” variant

versions-install = Install this version

versions-hold = Don't update automatically
    .tip = { care-pin-tip } { care-pin-update-tip }
