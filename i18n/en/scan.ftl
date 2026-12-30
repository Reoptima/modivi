scan-profile-plain = { $mc } — no mods

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = the game without mods

scan-file-not-pack = this is not a pack

scan-file-broken = the file is damaged
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Could not read { $file }. Scan again shortly.
scan-unread-short = Could not read the file yet

scan-file-not-resourcepack = this is not a resource pack (maybe it's an archive with packs inside)

scan-file-not-shader = this is not a shader

scan-file-not-datapack = this is not a data pack
scan-plugin-not-mod = it is a plugin for Paper and Spigot servers, not a mod

scan-folder-mods = mods

scan-folder-packs = resource packs

scan-folder-shaders = shaders

scan-folder-datapacks = data packs
scan-folder-plugins = plugins

scan-folder-world = data packs of the world “{ $world }”

scan-fix-remove = Remove

scan-fix-remove-old = Remove the old one

scan-fix-remove-name = Remove “{ $name }”

scan-fix-update = Update “{ $name }”

scan-fix-loader = Update { $loader } to { $version }

scan-fix-download = Download “{ $name }”

scan-fix-replace = Replace with { $version }

scan-library-off = Your mods need “{ $name }”. It's turned off.
scan-library-choice = Couldn't choose a mod for “{ $mod }”. Check the disabled mods in the list.
scan-enable-changed = Couldn't turn on the mod. Check the game and files again.
scan-fix-enable = Turn on “{ $name }”
scan-fix-off = Turn off “{ $name }”
# Beside a resource pack made for another game version that is on.
scan-fix-keep-on = Keep it on

scan-fix-config-back = Put back as it was

scan-fix-config-reset = Reset the settings

scan-loader-new = A new version of { $loader } is out: { $version } (you have { $have }). You don't have to update, but some new mods need it.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = A new version of { $loader } is out: { $version } (you have { $have }). This version of the game seems to have been set up by hand. Modivi doesn't change it, so that what was added to it isn't lost: the installer from the site puts a new version beside it, without those additions. You don't have to update, but some new mods need it.

scan-loader-new-other = A new version of { $loader } is out: { $version } (you have { $have }). { $launcher } installs it: you can update it in the instance's settings. You don't have to update, but some new mods need it.
scan-loader-new-server = A new version of { $loader } is out: { $version } (the server has { $have }). You can update it with the same installer the server was set up with. You don't have to update, but some new mods need it.

scan-stray = The folder “{ $folder }” has “{ $file }” in it, and the game can't see files like that. It's most likely not needed there.
scan-nested = The folder “{ $folder }” inside “{ $mods }” has { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } in it — the game doesn't load mods from folders inside “{ $mods }”.

scan-config-broken = The settings of “{ $name }” are broken (file “{ $file }”, line { $line }). Because of this, the game may not start.

scan-config-broken-file = The settings file “{ $file }” is broken (line { $line }). Because of this, the game may not start.

scan-twice = “{ $name }” is installed twice. The game will only use one copy, so it's better to remove the old one.

scan-not-a-mod = “{ $file }” doesn't look like a mod, so the game won't load it.

scan-not-a-mod-why = “{ $file }” doesn't look like a mod, so the game won't load it ({ $why }).

scan-wrong-loader = “{ $name }” is made for { $wants }. It won't work with { $have } in the selected game.
# Multiple loaders and no reliable last launch.
scan-choose-game = Choose a game version at the top of the window to check your mods. Modivi could not tell which version you last played.

scan-server-only = “{ $name }” is only for servers, so it does nothing in the normal game.
scan-client-only = “{ $name }” is a client-side mod: it is not needed on a server and may keep the server from starting.
scan-client-skipped = “{ $name }” is a client-side mod: the server does not load it. It does no harm but is not needed here, so you can remove it.

scan-dep-missing = “{ $name }” needs another mod, “{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}(version { $rule })
    }, and it isn't there.{ $search ->
        [failed] {" "}I couldn't find it on Modrinth, so search for it by name.
        [unfit] {" "}There is no version for your game on Modrinth.
       *[other] {""}
    }

scan-wrong-game = “{ $name }” is made for a different version of the game (it needs { $rule }, you have { $have }).

scan-dep-version = “{ $name }” needs a different version of “{ $dep }”: it needs { $rule }, but you have { $have }.{ $installer ->
        [yes] {" "}Update { $dep } with its installer.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = “{ $name }” only works with a different version of “{ $mod }”: it needs { $rule }, while the other mods work with { $other }. It won't start together with them.
scan-dep-optional = “{ $name }” doesn't work with every version of “{ $dep }”: it takes { $rule }, but you have { $have }. The game won't start with the two together.

scan-rule-or = {" "}or{" "}

scan-breaks = “{ $name }” and “{ $other }” don't work together, the author says. Keep just one.

scan-conflicts = “{ $name }” and “{ $other }” may not work well together, the author says.

scan-incompatible = “{ $name }” and “{ $other }” don't work together (it says so on Modrinth). Keep just one.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] “{ $name }” { $version } uses parts of “{ $other }” that version { $new } does not have.
   *[0] “{ $name }” { $version } uses parts of “{ $other }” that version { $new } does not have, so it may not work properly.
}

scan-unused-library = “{ $name }” is a library for other mods, but right now no mod needs it. You can remove it.

scan-bad-file = The folder “{ $folder }” has “{ $file }” in it: { $problem }.

scan-datapack-format = The data pack “{ $name }” in the world “{ $world }” is made for a different version of the game and may not work (format { $lo }–{ $hi }, needs { $want }).

# $state: "on" while the pack is on: the game switches it off as it starts, unless the player lets it stay (the button is scan-fix-keep-on). $told: "no" when its author wrote its versions wrongly.
scan-pack-format = { $state ->
        [on] To the game, the resource pack “{ $name }” is made for a different version, so it will turn the pack off when it starts. You can keep it on, but some pictures may look wrong
       *[off] The resource pack “{ $name }” is made for a different version of the game, so some pictures may look wrong
    }{ $told ->
        [no] {""}
       *[yes] {" "}(format { $lo }–{ $hi }, needs { $want })
    }.

scan-pack-missing = The resource pack “{ $name }” is turned on in the game, but its file is missing. The game will take it off its list when it starts.

scan-project-gone = The mod “{ $name }” has disappeared from Modrinth completely, although it used to be there. This happens when a virus is found in a mod, or when the author simply deletes it. Better remove it until you find out why.

scan-version-gone = Your version of the mod “{ $name }” was taken down from Modrinth. Old versions are usually removed like this, but sometimes versions with viruses are, too. Better install a different one.

scan-unknown-origin = I don't know where the mod “{ $name }” comes from: Modrinth has no such file. Did you download it yourself, from CurseForge, GitHub or the author's website? Then it's fine. If you don't remember where, better remove it.

scan-world-lacking = In { $place } you played with the mod “{ $name }”, and { $state ->
        [off] right now it is turned off
       *[missing] right now it isn't there
    }. If you go in without it, everything from it will be gone forever.

scan-overlap = “{ $pack }” replaces { $n } { $n ->
        [one] picture
       *[other] pictures
    } from “{ $other }”. That's fine, it's how packs work.

scan-keep-fits = this version works with the new one too

scan-keep-likely = will most likely start anyway

scan-keep-unknown = it isn't on Modrinth, so check the author's website
