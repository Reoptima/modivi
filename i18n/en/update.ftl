update-note = { $beta ->
        [0] A new version of Modivi is out: { $version }
       *[other] A beta version of Modivi is out: { $version }
    }

update-note-open = What's new
update-note-compact =
    { $note }
    { $button }

update-note-getting = Downloading the new Modivi… { $percent }%

update-note-ready = The new Modivi is downloaded and checked

update-window = { $beta ->
        [0] New Modivi version: { $version }
       *[other] New beta version of Modivi: { $version }
    }

update-window-have = You have { $version } now.

update-kicker = { $beta ->
        [0] Version { $version }
       *[other] Beta version { $version }
    }

update-news-none = It doesn't say what changed.

update-go = Update
    .tip = I'll download the new version from GitHub, check that it's whole, and put it in place of this one. This one is kept until the new one starts.

update-later = Later

update-page = Page on GitHub
    .tip = Open this version on the GitHub website

update-beta = This is a beta version: it's almost ready, but it can have bugs. If something breaks, you can download the previous version from GitHub.

update-no-file = There's no ready file for your system here. You can get it from the page on GitHub.

update-getting = Downloaded { $done } of { $total }

update-cancel = { common-stop }

update-ready = Done: the new version is in place and checked. Restart Modivi now?

update-ready-later = If not now, the new version opens by itself the next time you start Modivi.

update-restart = Restart
    .busy = Wait until the changes are finished

update-not-now = { update-later }

update-restarting = Opening the new version…

update-failed = Couldn't update: { $error }

update-error-answer = GitHub gave an answer I don't understand

update-error-busy = GitHub asks you to wait: too many questions from this computer right now. Try again in an hour

update-error-sums = this version has no list to check the file against, and I won't put it in without checking

update-error-damaged = the downloaded file doesn't match the one on GitHub: it got damaged on the way. I didn't change anything

update-error-folder = I'm not allowed to change files in the folder where Modivi is. Download the new version from the page on GitHub and put it in place of this one

update-error-start = the new version didn't start, so I put the old one back

update-error-start-file = the new version didn't start. The old one is here: { $file }. Remove “.old” from its name and it will work again

update-done = Modivi updated itself: you now have version { $version }

update-news-kicker = What's new in { $version }

update-news-title = What's new in Modivi

update-news-again = You can open this article again in the settings.

update-news-ok = Got it

update-section = Modivi updates

update-auto = Find out about new versions of Modivi

update-auto-hint = Once a day I ask GitHub whether a new version is out. I download it only if you click “Update” yourself.

update-betas = Offer beta versions of Modivi too
update-betas-hint = Betas are almost ready, but they can have bugs. Without the tick, I offer only stable versions.
update-betas-stays = Modivi stays on this beta version until a newer stable version is out.

update-version = { $beta ->
        [0] You have version { $version }.
       *[other] You have beta version { $version }.
    }

update-check = Check now
    .tip = Ask GitHub whether there's a new version

update-found = { $beta ->
        [0] Version { $version } is out — see what's new
       *[other] Beta version { $version } is out — see what's new
    }

update-latest = You have the newest version.

update-latest-stable = There's no newer stable version yet.

update-news-open = What's new in version { $version }

update-check-failed = Couldn't check: { $error }
