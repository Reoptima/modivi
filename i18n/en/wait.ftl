# Texts of src/screens/wait.rs: waiting for a newer game version: the mods waited for before a move to it.

## Pieces of the lines below
# The end of a short list: "Sodium, Iris and Lithium". $names: all but the last, already joined.
wait-and = { $names } and { $last }
# Two whole sentences after each other.
wait-sentences = { $first } { $then }
# When Modrinth was last asked. $days: how many days ago; $time: "14:05"; $when: "December 20, 14:20".
wait-looked = { $days ->
        [0] Checked today at { $time }.
        [1] Checked yesterday at { $time }.
       *[other] Checked { $when }.
    }
# $n of $all mods are ready for the new version.
wait-count = { $n ->
        [one] { $n } mod of { $all } is ready.
       *[other] { $n } mods of { $all } are ready.
    }

## The card on “New game version”. $version: the new game version.
wait-page = Wait for the mods
    .about = Tick the mods you won't switch without, and “{ main-nav-home }” will show which of them are out for { $version }.
    .go = Wait for { $version }…
# There is no newer version of the game yet.
wait-page-next = Wait for the next version
    .about = When a new version of Minecraft comes out, “{ main-nav-home }” will show which mods are ready for it.
    .go = Wait for the next one
# $n: how many mods are waited for.
wait-page-waiting = Waiting for { $n } { $n ->
        [one] mod
       *[other] mods
    }
# $names: the mods; more sentences follow.
wait-page-names = { $names }.
wait-who = Choose mods…
wait-stop = Stop waiting

## The window where the mods are ticked. $version: the new game version.
wait-choose = Wait for Minecraft { $version }
    .about = Tick the mods you won't switch without. When all of them are out for { $version }, a button to switch will appear on “{ main-nav-home }”.
    .ok = Wait
# $n of $all mods.
wait-choose-ready = { $n ->
        [one] { $n } mod of { $all } is ready already
       *[other] { $n } mods of { $all } are ready already
    }
# Over the list of mods.
wait-choose-list = Not ready yet
# Under a mod's name: why it matters, or what is known. $place: worlds, as worlds-place says them.
wait-choose-risk = Without it, things will disappear in { $place }
# The mod is out for the new version, but not what it needs. $needs: that library's (or mod's) name.
wait-choose-held = Out already, but the { $kind ->
        [library] library
       *[mod] mod
    } it needs, { $needs }, is not
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Out already, but doesn't work with { $needs } yet
wait-choose-stale = Not updated for over a year, may never come out
# $ago: "14 days ago".
wait-choose-updated = Updated { $ago }
wait-choose-not-yet = No version for it yet
wait-choose-libraries = No need to tick libraries: a mod counts as ready when the libraries it needs are out too.
# $n: how many; $names: their names.
wait-choose-unknown = { $n ->
        [1] { $names } is not from Modrinth, so I can't find out about it. Check its author's page.
       *[other] { $names } are not from Modrinth, so I can't find out about them. Check their authors' pages.
    }
# $loader: Fabric, Quilt, NeoForge or Forge.
wait-choose-net = While you wait, Modivi asks Modrinth and { $loader } once a day what is out.

## The row on the first page. $version: the game version waited for.
wait-home = Waiting for Minecraft { $version }
# No newer version is out yet. $version: the newest one, which the player has.
wait-home-next = Waiting for the next version of Minecraft
    .text = The newest one now is { $version }, and you have it. When the next one comes out, I'll show which mods are ready for it.
wait-home-ready = All the mods you were waiting for are out for Minecraft { $version }
# Mods that are not out and were not waited for. $n: how many; $names: their names.
wait-home-off = { $n ->
        [1] { $names } is not out yet: it will be turned off when you switch.
       *[other] { $names } are not out yet: they will be turned off when you switch.
    }
wait-home-asking = Finding out what is out already…
wait-home-silent = Couldn't find out what is out yet. I'll try again later.
# $loader: Fabric, Quilt, NeoForge or Forge.
wait-home-loader = { $loader } is not out for it yet, and mods don't work without it.
wait-home-newer = { $version } is out already, and mods may come out for it directly.
# The last mod waited for is out, but not what it needs ($needs).
wait-home-held = Only { $name } is left: it is out itself, but { $kind ->
        [library] its library
       *[mod] the mod it needs,
    } { $needs } is not.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Only { $name } is left: it is out itself, but doesn't work with { $needs } yet.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = The new versions are out, only the files themselves are left to check.
# $came: the mods out by now, $n: how many; $rest: the ones still waited for.
wait-home-part = { $n ->
        [1] { $came } is out already.
       *[other] { $came } are out already.
    } Still waiting for { $rest }.
wait-home-names = Waiting for { $names }.
# The answer is a few days old. $ago: "5 days ago"; $site: who does not answer since ("Modrinth"; none: there is no connection).
wait-home-old = { $site ->
        [none] That was { $ago }: there has been no connection since.
       *[other] That was { $ago }: { $site } has not answered since.
    }
# Buttons: to wait for a newer version instead; how to move a game that another program moves.
wait-newer = Wait for { $version }
wait-how = How to switch

## A game put beside another one: mods not out for its version, to be put in later. $version: the game's version
# $n: how many.
wait-absent = { $n ->
        [one] Waiting for { $n } more mod for { $version }
       *[other] Waiting for { $n } more mods for { $version }
    }
    .about = { $names }. Once they're out, you can install them from here.
# Some are out. $names: which.
wait-put = Out for { $version }: { $names }
    .ok = Install
# The window about them.
wait-missing = These mods weren't out for { $version } when the game was installed. Once they are, “{ main-nav-home }” will have the button “{ wait-put.ok }”.
# $name: a mod.
wait-missing-out = { $name }: already out
