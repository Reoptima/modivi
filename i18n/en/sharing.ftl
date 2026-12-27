sharing-title = Share a modpack
sharing-about = Give your modpack as a file, a picture or over Wi-Fi, or take someone else's.

sharing-give = Give mine

sharing-take = Take someone's

sharing-picture = Modpack picture

sharing-picture-hint = The easiest way: I'll copy a picture, and you paste it into a chat. Whoever gets it just copies it and presses “{ sharing-take-paste }” or { $keys } in Modivi. Only what's on Modrinth goes into the picture.

sharing-picture-make = Make a picture

sharing-wifi = Over Wi-Fi, to a computer nearby

sharing-wifi-hint = If you're on the same Wi-Fi. Everything goes over, even mods that aren't from Modrinth. On the other computer, open “Take someone's” and “Over Wi-Fi”.

sharing-wifi-start = Share over Wi-Fi

sharing-file = Modpack file

sharing-file-hint = Whoever gets this file just picks it in Modivi, under “{ sharing-take }”, or drags it into the window, and they'll have the same mods, resource packs and shaders. The file also opens in Prism and the Modrinth App.

sharing-save = Save everything to “Downloads”

sharing-pick = Choose what to include…
    .tip = Remove what you don't want to share, or take only what you need

sharing-list = List as text

sharing-list-hint = Names and links, to send in a chat.

sharing-copy = Copy the list

sharing-copied = List copied: paste it into a chat

sharing-server = Server mods

sharing-server-hint = I'll put only what a server needs into a separate folder (no minimaps, shaders or other things “for the eyes”) and write which Fabric to install there.

sharing-server-make = Make server mods
sharing-server-own = Is the server on this computer? Open “{ own_server-title }”
    .tip = There Modivi compares the server's mods with yours and fixes them itself

sharing-server-done = Server mods are ready: { $folder }

sharing-server-failed = Couldn't make the server mods: { $error }

sharing-take-wifi = Over Wi-Fi

sharing-take-wifi-hint = If the computer with the modpack is nearby, on the same Wi-Fi, and “Share over Wi-Fi” has already been pressed on it.

sharing-take-wifi-find = Find modpacks nearby

sharing-take-picture = As a picture

sharing-take-picture-hint = Copy the modpack picture from the chat and press “{ sharing-take-paste }” (or { $keys }). A picture saved as a file: choose it with the button or drag it into this window.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Paste picture
    .tip = I'll take the picture you copied, as { $keys } does, and show what's in this modpack.
sharing-take-picture-choose = Choose picture…

sharing-take-file = As a file

sharing-take-file-hint = Choose the modpack file (.mrpack) with the button or drag it into this window. First I'll show what will change, and only then I'll ask.
sharing-take-file-choose = Choose modpack file…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = A window for choosing a file opens, right in “Downloads”. You can choose from any other folder too.

sharing-pack-saving = Saving the modpack…

sharing-pack-saved = Modpack saved: { $file }

sharing-pack-failed = Couldn't save the modpack: { $error }

sharing-picture-name = Modpack for Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }

sharing-picture-packs = { $n ->
        [one] { $n } resource pack
       *[other] { $n } resource packs
    }

sharing-picture-shaders = { $n ->
        [one] { $n } shader
       *[other] { $n } shaders
    }

sharing-picture-how = Copy this picture and press “{ sharing-take-paste }” or { $keys } in Modivi, and you'll have the same modpack.

sharing-picture-left = { $n ->
        [1] Didn't fit in the picture because it's not on Modrinth: { $names }. A file like this can only go in a modpack file.
       *[other] Didn't fit in the picture because they're not on Modrinth ({ $n }): { $names }. Files like these can only go in a modpack file.
    }

sharing-picture-copy = Copy the picture

sharing-picture-save = Save to “Downloads”

sharing-picture-copied = Picture copied: paste it into a chat ({ $keys })

sharing-picture-saved = Picture saved: { $file }

sharing-picture-save-failed = Couldn't save the picture: { $error }

sharing-picture-too-big = Couldn't make a picture: that many files don't fit in one. Better save a modpack file.

sharing-picture-empty = Couldn't make a picture: none of the files you picked are on Modrinth.

sharing-give-title = Sharing over Wi-Fi

sharing-give-code = Modpack code

sharing-give-how = On the other computer, open Modivi, then “{ main-nav-more }”, “{ sharing-title }”, the “{ sharing-take }” tab and “{ sharing-take-wifi }”. This modpack will be there with the code { $code }.

sharing-give-waiting = Waiting for someone to take the modpack…

sharing-give-served = Files given: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows may ask whether Modivi can use the network. Press “{ $allow }”, or other computers won't see you.
    [macos] macOS may ask whether Modivi may accept incoming connections. Allow it, or other computers won't see you.
   *[other] If this computer has a firewall turned on, allow incoming connections for Modivi in it, or other computers won't see you.
}
sharing-allow-access = Allow access
sharing-cancel = Cancel

sharing-give-trouble = Other computers can't see you?

sharing-give-trouble-text = { $os ->
    [windows] Check that you're on the same Wi-Fi and it isn't a guest network. If Windows asked about the network and “{ $cancel }” was pressed, allow Modivi on the network in the Windows settings: find Modivi in the list and tick both boxes. This needs administrator rights on this computer.
    [macos] Check that you're on the same Wi-Fi and it isn't a guest network. If macOS asked about the network and the connections were denied, allow them for Modivi in the macOS firewall settings. This needs administrator rights on this computer.
   *[other] Check that you're on the same Wi-Fi and it isn't a guest network. If this computer has a firewall turned on (ufw or firewalld, for example), allow incoming connections for Modivi in it.
}

sharing-give-settings = Open Windows settings

sharing-give-stopped = Sharing over Wi-Fi has stopped: nobody took the modpack for 15 minutes.

sharing-give-failed = Couldn't start sharing over Wi-Fi: { $error }

sharing-give-resume-title = You were sharing a modpack over Wi-Fi

sharing-give-resume = Modivi closed while you were sharing a modpack. Share it again so all of it can be taken?

sharing-give-resume-ok = Share again

sharing-give-resume-no = No need

sharing-take-title = Modpacks nearby

sharing-take-looking = Looking for modpacks on your Wi-Fi…

sharing-take-none = Nobody yet. Check that:

sharing-take-none-shared = “Share over Wi-Fi” was pressed on the other computer, and a code shows there;

sharing-take-none-network = you're on the same Wi-Fi, and it isn't a guest network;

sharing-take-none-allowed = if that computer asked whether Modivi may use the network, it had to be allowed.

sharing-take-found = Check the code against the other computer's screen and press “Take”.

sharing-take-other-game = This modpack is for Minecraft { $theirs }, and you have { $mine }.

sharing-take-get = Take

sharing-take-failed = Couldn't take the modpack: { $why }

sharing-take-unreachable = the other computer doesn't answer. Maybe the sharing window was closed there? Try again.

sharing-take-cut = the connection broke. Try again.

sharing-take-too-big = the modpack is too big.

sharing-take-listing = Getting the list…

sharing-take-unfinished = Not finished: a modpack over Wi-Fi, { $done } of { $total } files received.

sharing-take-wrong = the file “{ $file }” didn't come as the list said.

sharing-get-from-friend = The files will come straight from the other computer; no internet is needed for that.

sharing-get-title = Taking a modpack over Wi-Fi

sharing-get-step-list = List

sharing-get-step-files = Files

sharing-get-step-put = Installing

sharing-get-step-check = Check
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: done
sharing-get-step-now = { $step }: now

sharing-get-files = Files received: { $done } of { $total } ({ $size } of { $all })

sharing-get-now = Now: { $file }

sharing-get-waiting = The other computer can't be seen right now. I'm waiting for Wi-Fi sharing to be open on it again; everything received is kept.

sharing-get-later = You can close this window, and even Modivi: next time I'll go on from the same place.

sharing-get-paused = Not finished: { $done } of { $total } files received. Go on? Wi-Fi sharing has to be opened again on the other computer.

sharing-get-putting = Putting the files in place…

sharing-get-done = Done! All the files are in place: { $n }.

sharing-get-missing = Files not in place: { $n }: { $names }. You can try again.

sharing-get-continue = Go on

sharing-get-cancel = Cancel completely

sharing-pick-title = What to put in the modpack

sharing-pick-hint = Untick what you don't want to share, or click “{ windows-untick-all }” and tick only what you need. Whatever the ticked mods can't run without, I'll add myself.

sharing-pick-find = Search…

sharing-pick-mods = Mods ({ $n })

sharing-pick-libraries = Libraries ({ $n })

sharing-pick-packs = Resource packs ({ $n })

sharing-pick-shaders = Shaders ({ $n })

sharing-pick-needed = needed for “{ $name }”

sharing-pick-strange = not from Modrinth: arrives unticked

sharing-pick-strange-picture = not from Modrinth: can't go into a picture

sharing-strangers = Not from Modrinth: { $names }. { $n ->
    [one] This mod arrives unticked, and whoever takes it decides whether to install it.
   *[other] These mods arrive unticked, and whoever takes them decides whether to install them.
}

sharing-pick-save = Save to “Downloads” ({ $n })

sharing-pick-picture = Make a picture ({ $n })

sharing-pick-wifi = Share over Wi-Fi ({ $n })


sharing-import-failed = Couldn't open the modpack: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = this file is not a picture, or it cannot be opened

sharing-import = Install the modpack “{ $name }”?
    .ok = Install
    .nothing = There's nothing to install: you already have everything from this modpack.
    .pick = Tick what to take. Your mods that aren't in the modpack stay where they are.

sharing-world-card-hint = One file: your world and the mods it was played with.

sharing-world-card-button = Choose a world

sharing-world-take = A world with its mods

sharing-world-take-hint = Choose the world file (.mrpack or .zip) with the button or drag it into this window. The world will appear in “Singleplayer” next to yours, and your worlds stay as they are.
sharing-world-take-choose = Choose world file…

sharing-world-import = Install the world “{ $world }” with its mods?
    .alone = Install the world “{ $world }”?

sharing-way-why-game = The modpack is made for “{ $theirs }” and you have “{ $mine }”, so it goes in as a separate installation. Your game and its worlds stay as they are.
sharing-way-why-mods = “{ $game }” already has mods of its own, and the modpack was put together without them, so it goes in as a separate installation.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Where to make the new installation's folder

sharing-get-blocked = Files blocked by antivirus: { $n }. I won't fetch them again.

sharing-changed-pack = If the modpack changed, cancel the transfer and select it again.
