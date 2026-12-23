

windows-undo = Undo

windows-tick-all = Tick all

windows-untick-all = Untick all

windows-toast-done = Done

windows-toast-done-n = Done: { $n } { $n ->
        [one] change
       *[other] changes
    }

windows-toast-failed = { $line } ({ $n } changes in all)

windows-toast-cancel = Cancel

windows-toast-undo-tip = Put it back as it was: the files are waiting in the backup

windows-toast-hide = Hide

windows-undo-title = Put it back as it was?

windows-undo-toast-note = Anything that appeared after this change won't be deleted: it goes to the backup.

windows-news = What's new:
windows-news-of = What's new: { $name }
windows-news-fold = What's new

windows-careful = Careful

windows-peek-waiting = Checking whether anything will break after the update…

windows-peek-failed = Couldn't check what would break: { $error }

windows-peek-fine = I checked: going by what the mods themselves say, nothing will break after the update.

windows-peek-breaks = The new versions themselves say it: with what you have installed, the game won't start.

windows-peek-after = After the update: { $problem }

windows-peek-update-too = Update “{ $name }” as well

windows-peek-hold = Don't update “{ $name }” yet
    .tip = I'll untick it. You can update it later, when the right versions of the other mods come out

windows-peek-unread = Couldn't read all the new versions: { $errors }

windows-kept = I'll leave as they are ({ $n })

windows-close-launcher = Close the game and the Minecraft Launcher before this.

windows-close-game = The game is open right now: everything goes in once you close it. If anything goes wrong, you can undo everything in “{ history-title }”.
windows-back-anytime = If anything goes wrong, you can undo everything in “{ history-title }”.
windows-close-server = Stop the server before this. If anything goes wrong, you can undo everything in “{ history-title }” of this server.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [one] Install a mod not from Modrinth?
   *[other] Install mods not from Modrinth?
}
    .ok = Install
    .wait = Wait a couple of seconds and read what it says here
    .text = A mod is a program: in the game it can do anything on the computer that any program can. { $n ->
        [one] This file is not from Modrinth, and Modivi has nothing to check it against:
       *[other] These files are not from Modrinth, and Modivi has nothing to check them against:
    }
    .trust = Only install { $n ->
        [one] it if you trust the person it's from.
       *[other] them if you trust the person they're from.
    }
    .antivirus = Before they go in, the antivirus will check each file.
    .antivirus-off = The antivirus is off or there isn't one, so it can't check the files.
    .antivirus-none = On this computer, Modivi can't check files with an antivirus.

windows-danger = { $n ->
    [one] The antivirus found a dangerous mod
   *[other] The antivirus found dangerous mods
}
    .text = { $n ->
        [one] The antivirus checked a mod not from Modrinth and found a threat in it. Modivi didn't install it:
       *[other] The antivirus checked mods not from Modrinth and found a threat in them. Modivi didn't install them:
    }
    .advice = Better not take any more files from the person { $n ->
        [one] it came from, and don't open this file yourself.
       *[other] they came from, and don't open these files yourself.
    }
    .ok = Got it

windows-viewer-count = { $n } of { $all }

windows-viewer-next = Next
windows-toast-in = { $what } (in “{ $game }”)

windows-way-own = As a separate installation
    .tip = Its own folder: its own mods, settings and worlds. Your game stays as it is.
windows-way-add = Add to my mods
    .tip = The pack's mods go next to yours in "{ $game }". Your mods stay.
windows-way-advice = recommended
windows-way-name = Name
windows-way-folder = Folder
windows-way-other-folder = Another folder…
windows-way-mine = Take my game settings: controls, language, sound and the server list
windows-way-will = What happens
windows-way-will-install = The Minecraft Launcher gets an installation "{ $name }" with its own game folder.
windows-way-will-plain = The launcher downloads the game itself on the first start.
windows-way-will-loader = Modivi puts { $loader } { $version } for Minecraft { $mc } there. The launcher downloads the game itself on the first start.
windows-way-will-files = { $n ->
    [one] { $n } file of the pack goes
   *[other] { $n } files of the pack go
} into the folder.
windows-way-will-remove = You can remove this whole installation in "{ games-title }": nothing is deleted, the folder goes to the backups.
windows-way-line = •  { $line }
windows-way-what = What to take: { $n } of { $total }
windows-way-launcher = Close the Minecraft Launcher if it's open: it writes its list of installations over the file.
windows-way-ok = Create installation
windows-toast-show = Show
windows-way-where = Where to play
windows-way-official = { games-official }
windows-way-will-modrinth = The Modrinth App hasn't installed this game for you yet, so the Modrinth App opens the pack itself: it installs the game and makes an installation of the pack right away.
windows-way-will-theirs = { $launcher } downloads the mods and the game itself. The new installation shows up in “{ games-title }” once you come back to Modivi; it is removed in { $launcher } itself.
windows-way-open = Open in { $launcher }
windows-way-opened = { $launcher } is opening with the pack
windows-way-not-opened = Couldn't open { $launcher }
windows-way-will-install-in = { $launcher } gets an installation "{ $name }".
windows-way-will-their-loader = { $launcher } downloads { $loader } { $version } for Minecraft { $mc } and the game itself on the first start.
windows-way-will-their-plain = { $launcher } downloads the game itself on the first start.
windows-way-will-remove-in = You can remove this installation in { $launcher } itself.
windows-way-close = Close { $launcher } if it's open: Modivi writes the new installation into its list.
windows-way-will-their-ready = { $launcher } already has Minecraft { $mc } with { $loader } { $version }: the installation is ready to play at once.

windows-way-archive = The launcher will open the whole archive, including mods from outside Modrinth. Modivi won’t scan them with an antivirus. Only open packs you trust.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Came out { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Came out { $ago }](term-fresh), but “{ $name }” needs it
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] All these updates are less than a day old, so none is ticked. You can wait until tomorrow or tick what you need.
       *[no] { $n } { $n ->
            [one] update is less than a day old, so it is
           *[other] updates are less than a day old, so they are
        } not ticked. Need { $n ->
            [one] it
           *[other] them
        } now? Tick { $n ->
            [one] it
           *[other] them
        } yourself.
    }
