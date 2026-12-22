# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Pin this version
care-pin-tip = Then “Update all” leaves this file alone, and it gets no update badge. You can always update it yourself.
care-pin-on = Pinned: “Update all” leaves it alone.
care-pin-held = Version { $version } is out, but this file is pinned, so it won't update by itself.
care-pin-update = Update anyway
care-pin-update-tip = It stays pinned, at the new version.
care-pin-mark = Pinned: “Update all” leaves it alone
care-pin-mark-held = Pinned. New version: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = “{ $a }” and “{ $b }” don't work together: both change how the game draws the world. The game may not start, or may crash.
care-known-shaders = “{ $a }” and “{ $b }” don't work together: both add shaders and get in each other's way. The game may not start, or may crash.
care-known-replaced = “{ $b }” already does everything “{ $a }” did, and together they get in each other's way.
care-known-fix = Turn off “{ $name }”

## Abandoned mods
care-stale = “{ $name }” hasn't been updated for a long time: the last change was more than { $years ->
        [1] a year
       *[other] { $years } years
    } ago, and Modrinth has no version of it for { $mc }. As long as it works, all is well.
care-archived = The authors no longer develop “{ $name }”: it's archived on Modrinth. As long as it works, all is well.
care-stale-home = { care-stale } Similar mods are on its page.
care-archived-home = { care-archived } Similar mods are on its page.
care-similar = Similar mods
care-similar-wait = Looking for similar mods…
care-similar-none = No similar mods for your game turned up.
care-similar-error = Couldn't look for similar mods: { $error }
care-similar-tip = Open this mod's page
care-similar-line = { $author } · { $count } { $n ->
        [one] download
       *[other] downloads
    } · { $about }
