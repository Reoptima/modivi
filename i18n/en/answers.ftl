answers-fix = Troubleshooting
answers-install = Installing and configuring mods
answers-files = Worlds, files and graphics
answers-more = Multiplayer and controls
answers-empty = No matches. Try one word like “crash”, “undo” or “key”.
answers-blocked = Close Help and finish what you're editing before opening another section.
answers-walk = Modivi overview
answers-noqueue = The queue is empty. Progress appears when you start an installation.
answers-results = Matching questions
answers-tip = Good to know
answers-glossary = Glossary matches
answers-back = Back to list
answers-stop = why does do my how can i to the a an in is what where game mod mods me it not on for won t

answers-crash = Why won't my game start?
    .words = { main-nav-crashes } crash crashes crashing launch startup error minecraft fails load opens closes
    .answer = Check “{ main-nav-home }” for launch errors first. If the game window closed, look at what happened at the last launch.
    .steps = Select “{ main-refresh }”. Compare the game version and loader with the mod's requirements.
        Open “{ main-nav-crashes }” and compare the time with recent changes. If an update triggered it, check “{ history-title }”.
    .note = Modivi reads local reports and logs. Some failures leave no record. Make sure you selected the right installation. When available, dismissing the notice on the home page keeps the report.
    .open = { tour-open } · { main-nav-crashes }

answers-undo = How do I restore an earlier mod version?
    .words = { history-title } rollback roll back downgrade undo update old previous restore deleted history backup
    .answer = If Modivi kept the backup, you can restore the entire change that updated the mod.
    .steps = Close Minecraft. In “{ history-title }”, open the update and check the versions and files.
        Select the “{ history-undo }” arrow and confirm. The restore appears in the history too.
    .note = Undo later changes to the same files first to avoid duplicates. No backup? Check “{ pages-other-versions }” on the mod page.
    .open = { tour-open } · { history-title }

answers-library = Why do I need another mod?
    .words = { main-nav-build } dependency dependencies library missing required extra fabric api
    .answer = Some mods rely on code shared in a library. It may add nothing visible on its own.
    .steps = Open the mod in “{ main-nav-build }”. Compare “{ page-fact-requires }” with the extra download.
        Open the library under “{ pages-tab-libraries }”. Check “{ page-fact-needed-by }” before switching it off.
    .note = If it's missing, look for a fix in “{ main-nav-home }”. The library must fit your game version and loader.
    .open = { tour-open } · { main-nav-build }

answers-queue = How do I resume a stalled download?
    .words = { queue-title } stuck queue paused retry interrupted network failed frozen
    .answer = The progress line says whether the queue needs a connection or is waiting for Minecraft to close.
    .steps = Select “{ queue-more }” and check the affected task. Close the game or reconnect.
        For a paused queue select “{ queue-go-on }”. For a failure use the retry button if offered.
    .note = Retry runs only failed actions. Files already installed stay in place.
    .open = { tour-open } · { queue-title }

answers-speed = How do I improve low FPS?
    .words = { speed-title } lag lagging slow stutter performance speed freezing memory RAM
    .answer = Shorter render distances reduce the amount of terrain the game draws.
    .steps = From “{ main-nav-more }”, open “{ speed-title }”. Check the recommendation under “{ speed-distance }”.
        Apply the suggested distances or select “{ speed-install }” by a compatible mod. Restart and compare FPS.
    .note = If distance settings are missing, run Minecraft once and quit. Restore changes in “{ history-title }”.
    .open = { tour-open } · { speed-title }

answers-issues = Has anyone reported this crash?
    .words = { main-nav-crashes } github bug known issue similar error author reports
    .answer = For eligible crashes Modivi checks the authors' GitHub issues for similar reports. If the loader refuses to start, Modivi reads the local log without searching GitHub.
    .steps = Open “{ main-nav-crashes }”. Current crashes are checked automatically. For older ones use “{ pages-authors-search }” when available.
        Open a result and compare the error and mod versions. A match alone doesn't prove the cause.
    .note = GitHub receives error words and a method name, never the whole log. If there's no match, review recent changes locally.
    .open = { tour-open } · { main-nav-crashes }

answers-game = How do I switch Minecraft installations?
    .words = { games-title } launcher profile folder prism modrinth curseforge atlauncher missing mods
    .answer = Your selection determines which mods, worlds and backups Modivi shows.
    .steps = If several installations are listed, select the game name above “{ main-play }”. Check the launcher and Minecraft version.
        Select “{ games-show }” beside the installation and verify “{ main-nav-build }”.
    .note = If it's missing, make sure the launcher created it, then select “{ games-again }”.
    .open = { tour-open } · { games-title }

answers-quiz = Which mods should I start with?
    .words = { quiz-title } beginner first loader fabric forge recommendations starter
    .answer = The picker suggests mods for your game and what you want to change.
    .steps = Open “{ quiz-title }”. If asked, choose a loader and select “{ quiz-next }”.
        Pick a goal such as “{ quiz-faster }”. Review the list, start installation and confirm with “{ quiz-ok }”.
    .note = No suggestions? Check your connection to Modrinth or browse “{ main-nav-catalog }”.
    .open = { tour-open } · { quiz-title }

answers-catalog = How do I install a mod by name?
    .words = { main-nav-catalog } catalog download add find new modrinth filters
    .answer = The Modrinth catalog filters releases for your game.
    .steps = In “{ main-nav-catalog }”, type the name and press Enter. Open the result and read the description.
        Select “{ catalog-install }”. Review any extra files before confirming. Look in “{ main-nav-build }” afterwards.
    .note = No results? Try “{ catalog-reset }” and check “{ catalog-hide }”. The author may not support your loader yet.
    .open = { tour-open } · { main-nav-catalog }

answers-mods = How do I disable a mod without deleting it?
    .words = { main-nav-build } toggle off enable remove installed update file jar missing
    .answer = The switch keeps the file but skips the mod on the next launch.
    .steps = Find it in “{ main-nav-build }”, turn off its switch and read any world warnings.
        To restore it, select “{ pages-show-off }” and switch it back on. Its page also offers “{ pages-other-versions }”.
        For updates, choose “{ pages-show-updates }”. Check the release notes before installing.
    .note = Avoid opening worlds that depend on it. Blocks and items could disappear permanently.
    .open = { tour-open } · { main-nav-build }

answers-upgrade = Will my mods work after a Minecraft update?
    .words = { pages-tab-upgrade } upgrade change version compatibility migrate
    .answer = Check which mods have compatible releases without installing anything.
    .steps = Open “{ pages-tab-upgrade }” under “{ main-nav-more }”. Choose a Minecraft version and select “{ upgrade-check }”.
        Review which mods would be disabled. Wait if a world needs any of them.
    .note = For third-party launchers change the game version in the launcher itself.
    .open = { tour-open } · { pages-tab-upgrade }

answers-tune = How do I find a mod setting?
    .words = { settings-all-title } config configure option parameter edit save settings search
    .answer = Search by name, key or a word from the description, even without the file name.
    .steps = Open “{ settings-all-title }”, type in “{ settings-search }” and choose the matching entry.
        Change the value, select “{ settings-save }” and review the changes before confirming.
    .note = Try the original key if nothing matches. Run the game with the mod once to create missing files.
    .open = { tour-open } · { settings-all-title }

answers-map = How do I see my world map?
    .words = { main-nav-home } save worlds terrain buildings 3d dimension
    .answer = The map uses terrain saved on this computer.
    .steps = In “{ main-nav-home }”, select a world under “{ pages-home-worlds }”.
        On “{ world-tab-map }”, choose a dimension and zoom in. Open “{ world_map-3d }” to inspect the area in depth.
    .note = Unexplored areas can be blank. If the world is missing, check the installation and game folder.
    .open = { tour-open } · { main-nav-home }

answers-trim = How do I trim unwanted terrain?
    .words = { main-nav-home } chunks regions shrink size world remove trim
    .answer = Trimming removes selected land including builds. Minecraft regenerates it on your next visit.
    .steps = Close the game. Open the world in “{ main-nav-home }”, select “{ world-tab-trim }” and review each dimension.
        Protect builds with “{ world_trim-tool-keep }”. Select “{ world_trim-go }” and check the summary before confirming.
    .note = The backup in “{ history-title }” allows undo and still takes up space. Deleting it is permanent.
    .open = { tour-open } · { main-nav-home }

answers-disk = How do I free disk space?
    .words = { space-title } cleanup storage cache backups delete full drive
    .answer = Check what takes up space first. Start with old logs you no longer need.
    .steps = Open “{ space-title }”, wait for the totals and find “{ space-free-title }”.
        Review the group before selecting “{ common-delete-forever }”. Select “{ space-again }” to check the result.
    .note = Close the game if files are busy. Deleting backups permanently removes the option to undo those changes.
    .open = { tour-open } · { space-title }

answers-packs = How do I install a resource pack ZIP?
    .words = { pages-tab-packs } textures sound archive resourcepack
    .answer = Modivi copies and enables the pack, leaving your original file in place.
    .steps = Close Minecraft. Open “{ pages-tab-packs }” in “{ main-nav-build }” and select “{ pages-build-file-pack }”.
        Choose the ZIP, review and confirm. Check the textures or sounds after launch.
    .note = If unrecognized, check for pack.mcmeta at the ZIP root. Undo installation in “{ history-title }”.
    .open = { tour-open } · { pages-tab-packs }

answers-shaders = How do I enable shaders?
    .words = { pages-tab-shaders } lighting shadows iris graphics zip shaderpack
    .answer = Use a compatible mod such as Iris. Only one shader pack can be active.
    .steps = Close the game. Open “{ pages-tab-shaders }” in “{ main-nav-build }” and select “{ pages-build-file-shader }”.
        Pick a ZIP and confirm. Check the switch by your chosen pack and launch Minecraft.
    .note = If nothing changed, check Iris and loader compatibility. Turn shaders off to compare FPS.
    .open = { tour-open } · { pages-tab-shaders }

answers-data = How do I use a data pack in one world?
    .words = { pages-tab-datapacks } datapack zip recipes
    .answer = Each world has its own data packs, enabled in Minecraft.
    .steps = Open “{ pages-tab-datapacks }” in “{ main-nav-build }” and check the world listed for the file.
        Pick the pack when creating a world. In an existing world use /datapack list if commands are allowed.
    .note = Dropping a data pack ZIP into Modivi won't install it. Check the world's datapacks folder if it's missing.
    .open = { tour-open } · { pages-tab-datapacks }

answers-share = How do I send a modpack to a friend?
    .words = { sharing-title } share receive transfer wifi wi fi code file picture mrpack
    .answer = Use Wi-Fi on the same network or send a modpack file or picture through chat.
    .steps = Open “{ sharing-title }”, choose “{ sharing-give }”, check the contents and select “{ sharing-wifi-start }”. Keep the code visible.
        On the other computer choose “{ sharing-take }”, then “{ sharing-take-wifi-find }”. Compare codes and select “{ sharing-take-get }”.
    .note = Can't connect? Check the network or send a .mrpack and open it with “{ sharing-take-file-choose }”.
    .open = { tour-open } · { sharing-title }

answers-server = Why can't I join a server?
    .words = { server-title } connect address port refused multiplayer friend
    .answer = Compare your version and mods with the information the server provides.
    .steps = Open “{ server-title }”. Pick a listed server or enter its address and select “{ server-address.check }”.
        Check the Minecraft version and missing mods. Test again after making changes.
    .note = If there's no reply, verify the address and port. A matching version doesn't guarantee entry when the mod list is hidden.
    .open = { tour-open } · { server-title }

answers-keys = How do I separate two actions on one key?
    .words = { keys-title } keybind conflict shortcut controls keyboard change button
    .answer = Reassign one of the actions that fire together.
    .steps = Close Minecraft. Find the conflict in “{ keys-title }” and select “{ keys-change-button }” for one action.
        Press a free key and select “{ keys-change-ok }”. The binding takes effect on the next launch.
    .note = No settings yet? Run Minecraft once and quit. Undo changes in “{ history-title }”.
    .open = { tour-open } · { keys-title }

answers-setup = How do I stop seeing beta updates?
    .words = { setup-title } modivi preferences language theme appearance channel alpha settings
    .answer = The update channel changes future suggestions. Installed files stay as they are.
    .steps = Open “{ setup-title }” with the gear and choose “{ pages-tab-mods }”. To change language or theme, use “{ setupflow-look }”.
        Under “{ setup-channel-title }”, choose “{ setup-channel-release }” and click “{ setupflow-apply }”. The next check will show stable releases.
    .note = If an update disappears, it may only be a beta. Wait for a stable release or switch back.
    .open = { tour-open } · { setup-title }

answers-access = How do I enlarge text and reduce motion?
    .words = { access-title } font size zoom animations contrast accessibility screen reader
    .answer = Modivi has its own display settings independent of Minecraft.
    .steps = Open “{ access-title }” under “{ main-nav-more }”. Increase “{ access-text }” and check readability.
        Enable “{ access-calm }”. Try “{ access-contrast }” if text blends into the background.
    .note = If animations stay off after switching back, check the system animation settings.
    .open = { tour-open } · { access-title }

answers-search = How do I jump to a page?
    .words = { search-button } search ctrl k shortcut magnifier file command find
    .answer = Global search finds pages, installed mods and settings. Help has its own search.
    .steps = Close Help. Select “{ search-button }” or press { $keys } and type a name or keyword.
        Select a result with the arrows and press Enter. Start with @sodium to narrow results to that mod.
    .note = Type at least three letters for settings. Check the selected installation if nothing matches.
    .open = { tour-open } · { search-button }
