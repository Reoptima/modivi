crash-what-block = block

crash-what-mob = mob

crash-what-item = item

crash-what-picture = picture

crash-when = { $month ->
        [1] January
        [2] February
        [3] March
        [4] April
        [5] May
        [6] June
        [7] July
        [8] August
        [9] September
        [10] October
        [11] November
       *[12] December
    } { $day }, { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = The computer ran out of [memory](term-ram), and [Java](term-java) had to stop. Close your browser and other heavy programs before playing.

crash-pc-memory-too-much = The computer ran out of [memory](term-ram), and [Java](term-java) had to stop. Close your browser and other heavy programs before playing. Also, the game was given too much: { $now } GB out of the computer's { $pc } GB. It's better to leave it { $give } GB.

crash-memory-give = The game ran out of [memory](term-game-memory): it could use up to { $now } GB. Give it { $give } GB. The computer has { $pc } GB, so there's enough left for other programs.

crash-memory-max = The game ran out of [memory](term-game-memory), and it can't be given more than { $now } GB: the computer only has { $pc } GB. A smaller render distance in the game's settings or fewer mods will help.

crash-memory-launcher = The game ran out of [memory](term-game-memory). Give it more: in the Minecraft Launcher open “Installations”, pick your version, click “More Options” and in “[JVM Arguments](term-jvm-args)” make the number after -Xmx bigger (-Xmx6G means 6 GB).

crash-memory-launcher-had = The game ran out of [memory](term-game-memory) (it had up to { $mb } MB). Give it more: in the Minecraft Launcher open “Installations”, pick your version, click “More Options” and in “[JVM Arguments](term-jvm-args)” make the number after -Xmx bigger (-Xmx6G means 6 GB).

crash-memory-other = The game ran out of [memory](term-game-memory). Give it more: open the settings of this instance in { $launcher } and raise the memory there.

crash-memory-other-had = The game ran out of [memory](term-game-memory) (it had up to { $mb } MB). Give it more: open the settings of this instance in { $launcher } and raise the memory there.

crash-java-mod = “{ $name }” is made for a newer version of Minecraft: it needs [Java](term-java) { $need }, but the game runs on Java { $have }. Install its version for your game.

crash-java-some = Some mod is made for a newer version of Minecraft: it needs [Java](term-java) { $need }, but the game runs on Java { $have }. Install mods for your version of the game.

crash-java-newer = Some mod is made for a newer version of Minecraft than yours. Install mods for your version of the game.

crash-missing-in-game = { $who ->
        [named] “{ $name }”
       *[some] Some mod
    } is looking for something in the game itself that isn't there: it is made for a different version of Minecraft. Install its version for your game.

crash-missing-in-mod = { $who ->
        [named] “{ $name }”
       *[some] Some mod
    } is looking for something in “{ $owner }” that isn't there: their versions don't fit each other. Update both, or go back to the earlier version of “{ $owner }” if you updated it recently.

crash-missing-mod = { $who ->
        [named] “{ $name }”
       *[some] Some mod
    } is looking for a part of another mod ({ $part }), and it isn't there. Most likely you need one more mod: the mod's page says what it requires.

crash-mixin = “{ $name }” couldn't hook its code into the game. This happens when a mod is made for a different version of Minecraft or gets in another mod's way. Update it, or turn it off.

crash-loading = The mod “{ $name }” didn't load, and the game stopped. This happens when it is made for a different version of Minecraft or has an error in it. Update it, or turn it off.

crash-disk-full = The disk ran out of space, and the game couldn't save a file. Free up some space: “{ space-title }” shows what takes up the most.

crash-gpu = The game ran on the weaker graphics card “{ $used }”, although the computer has a stronger one, “{ $better }”. { $os ->
    [windows] Turn it on for Minecraft: in Windows graphics settings click “{ $browse }”, { $java ->
            [found] pick the game's Java (you can copy the path with the button)
           *[unknown] pick the javaw.exe that starts the game
        } and set “{ $high }”.
    [macos] To have the game use the stronger one, turn off automatic graphics switching in the macOS battery settings.
   *[other] Start the game on the stronger one: many launchers have a setting for it, and without one the environment variable DRI_PRIME=1 helps (with an NVIDIA card, the prime-run command).
}
crash-browse = Browse
crash-high-performance = High performance

crash-driver = The graphics card driver crashed, not the game itself. What usually helps is installing a fresh driver from the graphics card maker's website.

crash-driver-vendor = The graphics card driver crashed, not the game itself. What usually helps is installing a fresh driver from the { $vendor } website.

crash-maximum = { $rule } or earlier
crash-fabric-missing = { $owner } needed { $target }, which was missing at the time.
crash-fabric-conflict = { $owner } is incompatible with { $target }. The installed version was { $found }.
crash-fabric-version = { $owner } required { $target }. The installed version was { $found }.
crash-fabric-unknown = { $name } — no active version confirmed
crash-fabric-now = In the game now · { $list }
crash-startup = The mod loader refused to start the game: some mods are missing or don't fit each other. Look at the “My game” page, because there's most likely a button there that fixes it.

crash-shaders-not-it = It's not the shaders: the game crashed both with and without them.

crash-shaders-on = These shaders were turned on during the crash: { $names }.

crash-shaders-try = These shaders were turned on during the crash: { $names }. Try a different shader or play without shaders. If the crash goes away, they were the reason.

crash-suspect-gone = “{ $name }” has been removed since then. If the crash doesn't come back, it was the reason.

crash-suspect-updated = “{ $name }” has been updated since then (it was { $then }, now it's { $now }), so the error may already be fixed.

crash-suspect-off = Turn off “{ $name }” and repeat the same steps in the game. Then turn the mod back on and compare results.

crash-suspect-several = The report doesn't show which of these mods is to blame. Check them one at a time, starting with “{ $name }”: turn it off, repeat the same steps in the game, and turn it back on. If the crash is gone without one of the mods, that mod is most likely the cause.

crash-no-suspect = The report doesn't show which mod is to blame. If the crash keeps happening, open the report and show it to whoever put your mods together, or to the mod's author.

crash-only-engine = The error only shows mods that almost everything passes through, and they are rarely to blame. If the crash keeps happening, show the report to the author of one of them.

crash-pack = You can also turn off the resource pack “{ $name }” for a while: it changes the thing the game broke on.
