games-title = Which installation to show
games-about = Modivi checks and changes the mods of the installation shown. While something installs for one, you can look at another.
games-find = Find an installation
games-shown-n = Showing { $n } of { $total }
games-shared = The versions in the .minecraft folder share their mods and worlds. An installation with its own folder has its own mods, settings and worlds.
games-mods = { $n } { $n ->
    [one] mod
   *[other] mods
}
games-played = played { $ago }
games-never = never played
games-shown = shown
games-show = Show
games-missing = Installation not here? Modivi sees the installations of the Minecraft Launcher, Prism Launcher, Modrinth App, CurseForge App and ATLauncher.
games-again = Look for installations again
games-pick = Change installation
games-official = Minecraft Launcher
games-own = { $what } · own folder

games-working = installing, { $pct }%{ $n ->
    [0] {""}
   *[other] {" "}· { $n } more queued
}
games-waiting = queued: { $n }
games-about-what = { $what } · { $played }
games-about-mods = { $mods } · { $played }
games-about-all = { $what } · { $mods } · { $played }
games-show-named = Show "{ $game }"
games-shown-named = "{ $game }" is shown
games-about-work = { $about }. { $work }

games-open-folder = Open the folder of "{ $game }"
games-remove = Remove installation "{ $game }"
games-remove-title = Remove installation "{ $name }"?
games-remove-ok = Remove installation
games-remove-launcher = The installation "{ $name }" leaves the Minecraft Launcher.
games-remove-folder = Its folder (mods, settings and worlds) moves to Modivi's backups. Nothing is deleted: you can bring it back in "{ history-title }".
games-remove-forever = You can delete the backup for good later in "{ space-title }".
games-remove-path = Folder: { $path }
