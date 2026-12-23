update-note = { $beta ->
        [0] A new version of Modivi is out: { $version }
       *[other] A beta version of Modivi is out: { $version }
    }

update-note-open = What's new
update-note-compact =
    { $note }
    { $button }

update-note-getting = Downloading Modivi { $version }… { $percent }%

update-note-ready = Modivi { $version } is downloaded and checked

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

update-ready = Done: Modivi { $version } is in place and checked. Restart now?

update-ready-later = If not now, this version opens by itself the next time you start Modivi.

update-restart = Restart
    .busy = Wait until the changes are finished

update-not-now = { update-later }

update-restarting = Opening Modivi { $version }…

update-error-answer = GitHub gave an answer I don't understand

update-error-busy = GitHub asks you to wait: too many questions from this computer right now. Try again in an hour

update-error-sums = this version has no list to check the file against, and I won't put it in without checking

update-error-damaged = the downloaded file doesn't match the one on GitHub: it got damaged on the way. I didn't change anything

update-error-folder = I'm not allowed to change files in the folder where Modivi is. Download the version you need from the page on GitHub and put it in place of this one

update-error-start = the downloaded version didn't start, so I put back the one you had

update-error-start-file = the downloaded version didn't start. The one you had is here: { $file }. Remove “.old” from its name and it will work again

update-done = Done: you now have Modivi { $version }

update-news-kicker = What's new in { $version }

update-news-title = What's new in Modivi

update-news-again = You can open this article again in the settings.

update-news-ok = Got it

update-back-title = Go back to stable version { $version }?
update-back-stays = Your mods, worlds, settings and copies stay as they are. Everything listed in “{ history-title }” can be undone in { $version } too.
update-back-not = What is only in the beta isn't in { $version }. What you did with it stays; those buttons and pages come back when a new stable version is out.
update-back-queue = First finish or drop the changes waiting in the queue: { $version } may not understand them.
update-back-go = Go back to { $version }
    .tip = I'll download it from GitHub, check that it's whole, and put it in place of this one. This one is kept until that one starts.

update-section = Modivi updates

update-auto = Find out about new versions of Modivi

update-auto-hint = Once a day I ask GitHub whether a new version is out. I download it only if you click “Update” yourself.

update-betas = Offer beta versions of Modivi too
update-betas-hint = Betas are almost ready, but they can have bugs. Without the tick, I offer only stable versions.
update-betas-stays = Modivi stays on this beta version until a newer stable version is out.
update-back = Go back to stable { $version }
    .tip = First I tell you what changes, and ask
update-back-any = Go back to the stable version

update-version = { $beta ->
        [0] You have version { $version }.
       *[other] You have beta version { $version }.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Modivi version: { $version }
       *[other] Modivi version: { $version } (beta)
    }
    .tip = Open “{ update-section }”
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
