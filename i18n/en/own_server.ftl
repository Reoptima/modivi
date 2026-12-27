# Texts of src/own_server/: "My server", a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client, its mods the client pack; a mod is
# client-side, server-side or needed on both (Modrinth's "Client-side", "Server-side", "Client and server").
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

# The page's name: "More", Ctrl+K and "Share pack" take it from here.
own_server-title = My server
own_server-about = A server in a folder on this computer: Modivi compares its mods with the client modpack and helps sync them.
own_server-empty = Show Modivi your server's folder
    .text = Look for [server.properties](term-properties), the mods folder and the startup file. Modivi saves scan results in the modivi folder. It won't start the server.
own_server-add-first = Choose the server's folder
own_server-add = Add a server
    .tip = Choose one more server folder
own_server-forget = Remove from the list
    .tip = The server goes only from this list. Its folder and files stay as they are.
own_server-pick = Where is your server?
own_server-reading = Reading the server's folder…
own_server-checking = Checking the server's mods…
own_server-gone = There is no server in { $folder } any more: the folder was moved or deleted.

## What a picked folder is
own_server-is-game = This is a game's folder, not a server's
    .text = { $folder } holds the client's files. For a server, choose the folder with [server.properties](term-properties) in it.
own_server-as-game = Open as the game
own_server-not-server = There is no server here
    .text = { $folder } has neither [server.properties](term-properties) nor the files a server's installer puts in. Choose the folder the server is started from.
own_server-both = Both a game and a server are here
    .text = { $folder } holds the files of both the client and a server. Open this folder as a server?
    .ok = Open as a server

## The server's card
own_server-on = Running
own_server-off = Offline
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } without mods
own_server-runs-unknown = { $engine } · couldn't find out the game version
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = The server has no [mod loader](term-loader): the mods stay in their folder and won't work.
own_server-answers = The server answers at [{ $address }](term-address): { $online } of { $max } players
    .note = While the server is running, Modivi doesn't change its files. You can still look and compare.
own_server-held = The server is running: its files are in use
own_server-silent = Nobody answers at [{ $address }](term-address): the server is offline
own_server-eula-none = The server has never been started. On its first start it makes the file eula.txt and stops at once: that's how it asks you to accept the [EULA](term-eula).
own_server-eula-false = The server won't start until eula.txt says eula=true: that's how the [EULA](term-eula) is accepted. Read the agreement and, if you agree, change it yourself: Modivi doesn't accept it for you.
own_server-eula-read = Read the EULA
own_server-eula-open = Open eula.txt
    .tip = The file opens in a text program: change false to true there and save it
own_server-again = { common-check-again }
    .tip = Read the server's folder once more and ask whether it is running
own_server-world = Open the world
    .tip = The map of this server's world, its players and their advancements. Here you can only look: Modivi changes nothing in the world.
own_server-folder = Open the folder
own_server-history = { history-title }
    .tip = What Modivi changed on this server. Any change can be undone.
own_server-problems = What holds the server back ({ $n })

## The server against the player's game, the client
own_server-verdict-in = The [client modpack](term-client-pack) matches the server: players with it can join
own_server-verdict-maybe = The mods are the same, but { $n } { $n ->
        [one] is
       *[other] are
    } in other versions: the server may not let players in
own_server-verdict-out = Players with this [client modpack](term-client-pack) can't join the server
own_server-verdict-game = The server has another game version or another [mod loader](term-loader)
own_server-count-not-on-server = The server lacks { $n } { $n ->
        [one] mod
       *[other] mods
    } from the client modpack
own_server-count-not-mine = The client modpack lacks { $n } { $n ->
        [one] mod
       *[other] mods
    } from the server
own_server-count-other = { $n } { $n ->
        [one] mod is
       *[other] mods are
    } in other versions
own_server-mine = The client modpack is the set of mods in your game { $game }
own_server-asking-modrinth = Still asking Modrinth which mods are [client-side](term-client-mod) and which are [server-side](term-server-mod)…
own_server-game-apart = The server has { $server }, and the client has { $mine }. First they need one game version and one [mod loader](term-loader): mods for another version won't run there.
own_server-loader-where = Modivi doesn't change the server's loader. It's put in with the server installer from the { $engine } website.
own_server-loader-none = The server has no [mod loader](term-loader). It's put in with a server installer, for example from the Fabric website. Modivi doesn't touch it.
own_server-to-server = Sync to server
    .tip = Put on the server the mods of the client modpack that it needs, replace other versions with yours and remove the client-side mods. You'll see a list with ticks first.
    .ok = Sync
    .note = The changes go into the server's folder “{ $name }”. Everything replaced or removed goes into a backup: undo it in “{ history-title }” of this server.
own_server-to-game = Get from server
    .tip = Put in the client the server's mods it doesn't have, and their newer versions. You'll see a list with ticks first.
    .ok = Get
    .note = I'll take the mods from the server's folder “{ $name }” and put them in your game. Undo it in “{ history-title }”.
own_server-share = Share client modpack
    .tip = Give players the client modpack as a file, a picture or over Wi-Fi. If it matches the server, they can join with it.
own_server-nothing = Nothing to change: it all matches already
own_server-running = The server “{ $name }” is running
    .ok = { own_server-again }
    .note = Mods aren't changed while the server is running: it holds them, and new ones would work only after a restart. Stop the server, then press “{ own_server-again }”.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Client and server ({ $n })
    .text = These mods are needed in the [client](term-client) and on the server, in the same versions: otherwise the server won't let the player in.
own_server-group-server = Server-side mods ({ $n })
    .text = [Server-side mods](term-server-mod) work only on the server: the client doesn't have them, and that's as it should be.
own_server-group-game = Client-side mods ({ $n })
    .text = [Client-side mods](term-client-mod) work only in the game: the server doesn't need them.
own_server-group-unknown = Side not specified ({ $n })
    .text = Modrinth doesn't know these mods, and the mods don't say their [side](term-side). Decide yourself.
own_server-group-notes = Just so you know ({ $n })
own_server-row-other = { $name }: client { $mine }, server { $theirs }
own_server-row-not-on-server = { $name }: not on the server
own_server-row-not-mine = { $name }: not in the client
own_server-row-same = The same ({ $n }): { $names }
own_server-row-extra = { $name } is a [client-side mod](term-client-mod) on the server: it may keep it from starting
own_server-row-skipped = { $name } is a [client-side mod](term-client-mod) on the server: the server does not load it, you can remove it
own_server-row-unsure-mine = { $name }: in the client, not on the server
own_server-row-unsure-theirs = { $name }: on the server, not in the client

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Put on the server
own_server-group-swap = Another version on the server: replace with the client's
own_server-group-extra = Client-side mods: remove from the server
own_server-group-out = Only on the server, but the client needs them too: remove from the server
own_server-group-unsure = Side not specified: put on the server
own_server-group-take = Put in the client
own_server-group-newer = Newer on the server
own_server-group-unsure-game = Side not specified: put in the client
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
own_server-line-swap = { $name }: from { $from } to { $to }{ $newer ->
        [theirs] {" "}(newer on the server)
       *[no] {""}
    }
own_server-line-newer = { $name }: from { $from } to { $to }
own_server-line-out = { $name }
own_server-kept = { $name }: a server-side mod, stays

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Plugins ({ $n })
own_server-plugins-none = The plugins folder is empty so far.
own_server-plugins-update-all = Update all ({ $n })
    .tip = New versions from Modrinth for this server. You'll see what's new in them first.
own_server-plugin-is-on = The plugin is on. Switched off, it stays in the folder and the server just doesn't load it.
own_server-plugin-is-off = The plugin is off. Switch it on, and the server loads it at its next start.
own_server-plugin-for-paper = Paper only
own_server-plugin-not-on-modrinth = not on Modrinth
own_server-plugin-settings = Settings
own_server-plugin-update = Update to { $version }
own_server-settings = Server settings
    .tip = Server properties (server.properties) and the server's other settings files, in the same window as the mods' settings
    .mods = Server properties (server.properties) and the settings of its mods from the config folder, in the same window as your game's mods' settings
own_server-not-plugin = it is not a plugin
own_server-plugin-is-mod = it is a mod, not a plugin: Paper and Spigot don't run mods
own_server-plugin-broken = its plugin.yml can't be read
own_server-plugin-bad = The plugins folder has “{ $file }”: { $why }. It most likely doesn't belong there.
own_server-plugin-twice = The plugin “{ $name }” is there twice. The server loads only one; better remove the old one.
own_server-plugin-needs = “{ $name }” needs the plugin “{ $dep }”, and it isn't there. Without it, “{ $name }” won't start.
own_server-plugin-newer = “{ $name }” is made for Minecraft { $api } and newer, and the server is { $mc }. The server won't load it.
own_server-plugin-paper-only = “{ $name }” works only on Paper, and this server is Spigot.
