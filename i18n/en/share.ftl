share-pack-file = Modpack { $mc } { $time }

share-pack-name = Modpack { $mc }

share-pack-summary = Made in Modivi

share-server-folder = Server mods { $mc } { $time }

share-server-readme = READ ME

share-server-title = Mods for a Minecraft { $mc } server

share-server-put = Put all the .jar files from this folder into the mods folder on the server.

share-server-loader = The server needs { $loader } { $version } for Minecraft { $mc }.

share-server-no-loader = The server needs Minecraft { $mc }.

share-server-taken = Included: { $n }.

share-server-left = Not included, because they are only needed in the game itself, not on a server ({ $n }):

share-server-unsure = Included just in case, because Modrinth has no information about them ({ $n }):

share-list-title = My mods for Minecraft { $game }

share-list-mods = Mods ({ $n }):

share-list-packs = Resource packs ({ $n }):

share-list-shaders = Shaders ({ $n }):


share-no-index = the file has no mod list — it is not a Modrinth modpack (.mrpack)

share-no-name = no name

share-other-game = The modpack is made for Minecraft { $theirs }, but you have version { $mine } selected.

share-other-loader = The modpack has mods for { $theirs }, but you have { $mine }.

share-offline = No connection to Modrinth: there's nothing to check the files against right now, and I couldn't find out the versions of the mods in the modpack. Where it's not clear which is newer, you decide.

share-lan-offline = No connection to Modrinth. I can't check the files from the other computer right now. Review what's selected.

share-strange = A mod is a program. The unticked mods are not from Modrinth: Modrinth doesn't know these files, so there's nothing to check them against. Tick them if you trust the person they're from.

share-strange-offline = A mod is a program. There's nothing to check the unticked mods against right now: no connection to Modrinth. Tick them if you trust the person they're from.

share-have = You already have exactly the same: { $n }.

share-foreign = Files not from Modrinth that I'll skip: { $n }.

share-other-files = I won't touch the settings and other files from the modpack ({ $n }), only mods, resource packs and shaders.

share-kept-newer = { $name }: you have { $ours }, which is newer than the modpack's ({ $theirs })

share-update-line = { $name }: from { $ours } to { $theirs }

share-unsure-line = { $name }: you have { $ours }, the modpack has { $theirs }
share-ver-unsure = you have { $ours }, the modpack has { $theirs }

share-group-get = You don't have these — download

share-group-take = You don't have these — take from the modpack file

share-group-newer = Newer in the modpack — update

share-group-unsure = Not sure which is newer — replace with the modpack's version?

share-group-friend = You don't have these — take over Wi-Fi

share-group-friend-unknown = You don't have these — take over Wi-Fi (Modrinth doesn't know these files)

share-group-strange = Mods not from Modrinth — install if you trust the sender

share-picture-none = there's no Modivi modpack in this picture

share-picture-newer = this picture was made by a newer Modivi; please update the program

share-picture-gone = Files no longer on Modrinth that I'll skip: { $n }.

share-group-world = The world — into “Singleplayer”

share-world-line = “{ $world }” ({ $size })

share-world-line-renamed = “{ $world }” ({ $size }). You already have a world with that name, so this one will be called “{ $name }”.

share-world-programs = I'll skip { $n ->
    [one] { $n } program
   *[other] { $n } programs
} from the world “{ $world }”: the world doesn't need them.

share-group-settings = Modpack settings
share-settings-line = Mod and game settings from the modpack: { $n } { $n ->
    [one] file
   *[other] files
}
share-settings-put = Settings from the modpack are in place: { $n } { $n ->
    [one] file
   *[other] files
}
