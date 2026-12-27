server-title = Check a server

server-about = I ask the servers in your list in the game (“Multiplayer”) and the one whose address you type, the same way the game itself asks them. And only while this window is open.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Server address
    .hint = Server address: play.example.org or 192.168.1.5
    .check = Check

server-empty = There are no servers in the game yet.

server-empty-how = Type an address above, or add the server in the game itself: press “Multiplayer”, then “Add Server”. Then press “{ common-check-again }” here.

server-asking = Asking the server…

server-again = { common-check-again }
    .tip = Ask all the servers again. I'll read the list of servers again too.

server-verdict-in = Will let you in

server-verdict-version = Version fits

server-verdict-maybe = Might not let you in

server-verdict-out = Won't let you in

server-verdict-gone = Not answering

server-no-name = There's no such address. Check that it's written correctly in the game.

server-closed = The server isn't answering: it's switched off, or its address or [port](term-port) is different.

server-silent = There's something at this address, but it doesn't answer like a Minecraft server.

server-same-game = Same game version: { $version }.
    .named = Same game version: { $version } ({ $server }).

server-other-game = The server has version { $theirs }, and you have { $mine }. The game will say “Incompatible version!”: you need the same version as the server.
    .unnamed = The server has a different game version, and you have { $mine }. The game will say “Incompatible version!”: you need the same version as the server.

server-players = Playing: { $online } of { $max }.
    .only = Playing: { $online }.
    .hidden = The server doesn't say how many are playing.

server-players-names = Playing: { $online } of { $max } — { $names }.
    .only = Playing: { $online } — { $names }.

server-full = The server is full: it will let you in when someone leaves.

server-other-loader = The server has mods for { $theirs }, and you have { $mine }: you can't get in with mods like that.

server-mods-none = The server has no mods that the game needs too.

server-mods-same = You have all the server's mods, in the same versions ({ $n }).

server-mods-missing = You don't have some mods the server has ({ $n }): { $names }.

server-get = Get what's missing ({ $n })
    .tip = I'll find these mods on Modrinth, in the same version as on the server, and ask what to install.

server-get-looking = Looking on Modrinth…
server-refused = Last time the server didn't let you in: { $n } { $n ->
        [one] mod was
       *[other] mods were
    } missing
server-refused-get = Install
    .tip = Find these mods on Modrinth for your game and ask what to install

server-mod-other = { $name }: the server has { $theirs }, you have { $ours }.

server-mod-versions = Other versions
    .tip = All versions of this mod: you can install the one the server has.

server-mods-cut = The server didn't send the whole list of mods: it's too long. I checked what came.

server-neoforge = The server runs NeoForge: it doesn't say in advance which mods it has. I checked only the game version. The list of mods is usually on the server's website, or its owner has it.

server-no-mods = The server doesn't say which mods it has: plain servers and Fabric servers don't. I checked only the game version. The list of mods is usually on the server's website, or its owner has it.

server-ms = Response: { $ms } ms

server-get-title = Install mods for the server “{ $server }”?
    .ok = Install

server-get-note = I take mods only from Modrinth and check every file.

server-group-same = You don't have these — download the same version as on the server from Modrinth

server-group-near = Modrinth doesn't have that version — install another one? The server may not let you in with it.
server-group-newest = Missing for the server: the newest version for your game

server-get-line = { $name } { $version }

server-near-line = { $name }: the server has { $theirs }, Modrinth has { $ours }

server-get-not-found = Not found on Modrinth for your game ({ $n }): { $names }. Ask the server's owner where to get them: servers often have their own modpack file. If you're offline right now, try again later.

server-get-none = I didn't find these mods on Modrinth for your game. Ask the server's owner for its modpack file.
