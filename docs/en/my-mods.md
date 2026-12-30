[Русский](../ru/my-mods.md) · [Back to README](../../README.md)

# My mods

Everything installed in the game, in tabs for mods, resource packs, shaders and data packs, recognised on Modrinth and
shown with icons and authors. A switch turns a file off without deleting it. Every question before a change (updates,
installing a modpack, Fix everything) shows each mod as the list does: icon, name, version and Modrinth's description.
Updates show the changelog first, and a check reads the new versions' metadata to report what would break before anything is downloaded. Files from disk
(**Mod from file…**, or dropped onto the window) are checked before they go in. The instances of other launchers work
the same way.

<p>
  <img src="../screenshots/en-modpack.webp" alt="My mods: the mod list narrowed by a search, with a switch and the version of each mod" width="49%">
  <img src="../screenshots/en-mod-page.webp" alt="The versions of a mod: what is new in each newer version, and the button to update" width="49%">
</p>

## Managing mods, resource packs, shaders and data packs

- Files are recognised on Modrinth by SHA-1 and shown with their icons, authors and categories.
- **Turn off without deleting:**
  - a mod gets `.disabled` appended;
  - a resource pack is removed from `options.txt`. One made for another game version that is turned on goes into
    `incompatibleResourcePacks` there as well, as the game itself does it: otherwise the game would switch it off when it
    starts;
  - a shader is chosen in Iris' settings.
- **A copy of the world before a mod is removed.** If a world has blocks, items or creatures of a mod that is being
  removed or turned off, Modivi offers to copy that world first:
  - worlds that already have a copy newer than the last time they were played are not ticked;
  - if a copy cannot be made, the mod stays where it is;
  - undoing the removal in **What Modivi changed** can also bring back the worlds played since then from their copies.
    After a mod is turned off, the copy is on the world's **Copies** tab.
- **Updates**, one at a time, all at once or only the selected ones: the button above the list updates the mods selected
  in it, or all of them when none is selected:
  - the changelog of every version newer than yours is shown before updating;
  - "Update all" skips disabled files and never moves a release to a beta;
  - when the new version is less than a day old, the line under the mod says when it came out;
  - the card on the home page names what can be updated: "1 resource pack", "3 mods", or "4 files" when the kinds differ.
    Its **View** button and **Updates** in the search (Ctrl+K) open one window with all the new versions: of mods, resource
    packs, shaders and data packs. What already waits in the queue is left out;
  - next to the number of files, each tab has a blue mark: how many of them can be updated. In a narrow window it is a
    dot by the tab's icon instead.
- **Versions and variants.** **Install** follows the update channel from Settings (a beta only where there is no
  release); **Other versions** picks a version for this game before installing (pinned unless unticked). A version in
  several files (Sildur's Vibrant Shaders 2.02: Lite … Extreme) asks which; an update keeps the variant installed.
- **How many mods can be updated.** The card of the updates gives the number that will go in, not of all the versions that
  are out; the button, the **With updates** filter and the update window show the same number from the same reckoning. The
  others are marked in the list, "The new version doesn't fit yet", and a click shows why.
  - The reckoning runs in the background after the game is checked. It reads the metadata of the new versions, small files
    first, up to 50 MB at a time. When the limit is reached, the card says "New versions are out: N", and the update window
    reads the rest: it has no limit. The setting **Check big modpacks ahead of time too** lifts the limit;
  - what was read is kept in `modivi/versions-v14.json` by the file's SHA-1 and is not downloaded again. Which versions are
    out and what works with what is not kept: it is asked and worked out anew at every check. If Modrinth does not answer,
    no number is given;
  - nothing is read ahead while the game is open, a task is running, downloading in small parts is on, or the pre-update
    check is off;
  - when Modrinth's answer is more than an hour old, Modivi asks again once you come back to its window. The list, its
    scroll position and the ticks stay as they were.
- **Check again**, above each list and on the home page, reads the game's files anew and asks Modrinth about new versions.
  The search, the scroll position and the ticks stay as they were.
- **Changes made without Modivi** (a mod put in by hand, or by another program) show up once you come back to its window.
  Modivi compares the names, sizes and times of the mods, resource packs, shaders, settings files and `options.txt`, and
  reads the game again only if something differs. While the game is open, a task is running or a window with a question is
  open, this waits.
- **Pre-update check:**
  - Modivi reads the metadata of the new versions straight from the CDN with HTTP range requests instead of
    downloading the jars. Measured in November 2026: FerriteCore 73 KB (its whole jar), Lithium 150 KB of 0.9 MB,
    Sodium 0.8 MB of 1.9 MB, Distant Horizons 4.9 MB of 28 MB. Fabric API, which is mostly nested jars, costs about
    its full 1.8 MB;
  - it then runs the same checks as if the updates were already installed, and reports what would break before
    anything is downloaded. The Update or Install button stays off until the check ends;
  - mods that can only be updated together stand next to each other, and ticking one moves the ticks of the others. The
    tie can go one way: an add-on is not updated without its library, while the library can go without the add-on. When
    a selected mod needs more updates, Modivi adds them and says so;
  - updates that do not fit another mod stand apart, unticked, and are not counted in "Update N files?". On the right is
    the mod in the way and the rule, from its file or from the new version. If no other mod needs it, there is a button to
    switch it off and update; such updates can also be ticked by hand. When the cause is the loader, the game version,
    Java or a mod that is missing, that cause and its fix are shown instead;
  - the libraries packed inside a new version are read too. When a mod no longer carries something another mod needs,
    even one that is not being updated, or a new version lacks a mod, and Modrinth has it, that mod comes along with the
    update: a line that says what needs it, with a tick tied to theirs. The version is the one that meets the
    requirement, with its own dependencies and incompatibilities; it is not always the latest. Without one that fits,
    the update stays among those another mod is in the way of, with the cause named;
  - what the mods' code calls is compared too. When classes are gone from the new version of a mod and an enabled mod that
    requires it calls them, the update does not go in, whatever the two descriptions say, and the window names that mod. A
    class that this mod, another enabled mod or a jar packed inside still has is not gone. If a mod only suggests the
    updated one, the update goes in with a warning under it. When the mod in the way has a beta or alpha version that would
    do and the update channel does not offer such versions, the window names it. The same is checked in the downloaded
    files, and when an older version is put back. Missing methods in a class that is still there are not looked for;
  - the other direction is checked as well: a new version of a mod may call classes that the installed version of the mod
    it needs does not have yet, while its newer version does. Then the two updates go in together, and without the second
    one the first stays out. What a new version calls is known once its file has been downloaded, so this usually shows
    before the replacement and not in the window. Without a newer version to compare with nothing is said: a missing class
    may belong to an optional mod that is not installed. Nor is it said of a mod that also calls classes only the installed
    version has: it is written for both;
  - to know what a mod calls, its jar is read whole, once: the result is kept in `modivi/calls.json` by the file's SHA-1.
    Jars are read only when a class is gone;
  - a new version that could not be read stays in the list, marked as not checked. When only a part packed inside was
    not read, the mod is marked as not fully checked, and the window does not say that nothing will break.
- **Updates that need each other go in together or not at all.** All the files are downloaded first. Before replacing
  anything, Modivi reads them whole and runs the checks again. If a file did not download, or has a problem the window
  did not mention, the mods tied to it stay as they were and the result names the cause; the other updates go in. An
  update that Modivi added only for another one stays out together with it. The
  same goes for every replacement of a version: Fix everything, Other versions, a file from the disk, a pack, files from
  a friend, the mods of your own server. If a file turns out to be busy during the replacement, the files of its set that
  already went in are put back. If Modivi is closed while the files download, nothing in the game has changed, and it
  offers to continue at the next start.
- **A new problem after a change.** After any change Modivi compares the game's problems with those before it. If there is
  a new one it had not warned about, the result names it and offers to fix it or to undo the change.
- **Finding the affected mod.** Launch problems come before optional updates on the main page, and **My mods** has
  a **With problems** filter (libraries included) that works together with search and grouping.
- **Going back to an older version.** When a mod needs another game version and has no fitting update, Modivi offers
  the project's earlier release for this game, loader and update channel, as a choice of its own. The same when two
  mods clash: Modivi looks back through the versions that were here before and offers the latest one whose file from
  the backup gets on with the rest; the other mod can be removed there too, and **Fix everything** leaves it alone.
  Before replacing
  the file (also for an older version picked in the versions window, and with the pre-update check switched off), it
  checks the downloaded jar against the enabled mods and Modrinth's declarations; a new conflict, a broken
  requirement or a check that could not finish stops the replacement. The mod is then pinned (by default), and the
  old file can be put back from the history. If the mod's things are in worlds, the question names these worlds and offers to
  copy them first: what the older version does not have would be lost there. Incompatibilities the mods do not declare
  can still get through.
- **Pinned versions.** A mod, pack or shader can be pinned on its page. "Update all", the update counts and **Fix
  everything** leave it alone; its page still says when a newer version is out, with an **Update anyway** button.
  Pins are kept per game, in `modivi/pins.json` of that game folder, by the mod's id and its Modrinth project. Updated
  by hand, a pinned mod stays pinned at its new version.
- **A mod file from disk is checked before it goes in.** Pick one or several `.jar` files with "Mod from file…" in
  "My mods", or drop them onto the window:
  - each is read (`fabric.mod.json`, `quilt.mod.json` or `mods.toml`) and recognised on Modrinth by SHA-1;
  - then the same reckoning runs as [before a mod from the catalog is installed](find.md): game version and loader,
    missing dependencies, version ranges, declared and known incompatibilities, the updates of installed mods it needs;
  - one window shows, per file, what it is, whether it fits and which current problems it would solve. Missing
    dependencies found on Modrinth and the updates it needs come along with it and are named under it. If an installed
    mod that no other mod needs is in the way, the window offers to switch it off; that is not ticked beforehand. A file
    made for another game version or loader is offered as the version Modrinth has for this game instead. A file that is
    already installed, older than the installed copy or broken is said so and not ticked;
  - the file is **copied** into `mods` (the original stays where it was), replacing an older copy of the same mod, as
    an ordinary change that can be undone.
- **Resource packs and shaders from a file.** "Resource pack from file…" and "Shader from file…" on their tabs, or
  `.zip` files dropped onto the window. A `.zip` says nothing by its name, so it is told by what is in it (only the
  archive's list of names is read, in the background): `pack.mcmeta` at the top is a resource pack (a data pack when
  it has `data/` and no `assets/`), a `shaders/` folder is a shader pack, `modrinth.index.json` a Modrinth pack. A
  question lists the files; each is **copied** into `resourcepacks` or `shaderpacks` (the original stays where it is)
  as a change with a backup, undone in "What Modivi changed". It goes in switched on (of several shader packs, the
  first): `options.txt` or `config/iris.properties` is kept in the same entry, so the undo switches it off again. Not
  while the game is open.
  Data packs are recognised but not put in: they belong to a world.
- **Libraries** are listed separately, each with the mods that depend on it. Libraries nothing depends on any more
  are flagged.
- **Views:** a plain list, by author (so mod series such as *RPG Series* stay together), by Modrinth category, or with
  add-ons under the mod they extend (Sodium Extra under Sodium).
- **Search within a list** (Ctrl+F): the box sits in the row of filters it works together with and matches as the
  search window does (slips, the other keyboard layout). While the box or a filter narrows the list, it says how many
  rows are shown of how many. When nothing is found, it says what was looked for and where, and offers to search
  without the filter (with how many that would find), to clear the box, or to look the words up on Modrinth.
- **Mod page:**
  - the Modrinth description, rendered natively: Markdown and the common HTML (tables, alignment, image sizes,
    collapsible sections);
  - the gallery;
  - where the mod runs (client/server);
  - its dependencies and the mods that depend on it;
  - links, and any other version to switch to.
- **Abandoned mods.** A mod is noted when its Modrinth project is archived, or when it has not changed for a year and
  has no version for the game version in use. This is only a note under "Just so you know" on the main page;
  its **Similar mods** button opens the mod's page, which lists similar mods for this game from Modrinth's search (by
  the words of its name, then of its description, within its categories, leaving out its own add-ons and its author's
  other mods). The search runs only when such a page is opened, at most three requests, once per session.
- **Removed from Modrinth.** Modivi notices when Modrinth stops serving a file it once recognised. It tells a
  pulled version (offers a replacement) apart from a project that is gone entirely.
- **When Modrinth does not answer.**
  - The list keeps the names, icons, authors and categories from the last check that worked (`modivi/modrinth.json`).
    Updates are not offered until Modrinth answers again.
  - The cause is named in words wherever a request fails (the main page, the catalog, a mod's page, Pick mods, the
    versions, Modivi's own update): no connection, the site down (5xx), this network refused (403/451), too many
    requests (429), or a retired API version (410, which needs a newer Modivi). A site's certificate that is not valid
    on the computer's date is reported as a wrong clock, together with the date the computer shows. A certificate the
    system does not trust is reported as something replacing the connection: an antivirus, or a school or work network.
    The certificate check itself cannot be switched off. Every such failure has a **Try again**
    button next to it that repeats that request: in the catalog, on a mod's page (its description, and what changed in
    an update), in Pick mods, in the versions list, in the move to another game version, in the check of what updates
    would break, and in Modivi's own update and its check. The error as it came is under **Details**, with **Copy**.
  - A failure of the disk or of a file on this computer is not blamed on the network. The common ones are named in
    words: no space left on the disk, the file open in another program, no access to it, the file missing, a damaged
    or partly downloaded pack file. The cause is read from the system's error (its kind, or its code, such as Windows'
    112 for a full disk), not from its wording. Anything else is shown as the system reports it.
  - A missing Fabric API can still be installed. It comes from Fabric's own Maven repository and is checked against
    the SHA-1 published next to it. The file is the same one Modrinth serves.
- **Download in small parts** (Settings, beta, on by default; it does nothing until it is needed).
  - While it may switch itself on, each file starts with its first 64 KB asked on their own, given 8 s to arrive once
    the answer began (the answer itself may take as long as ever to begin). Where such a start stalls twice, Modivi
    switches to small parts by itself. The rest of a file comes the usual way, and a pause in it is waited out as before.
  - Files then come from Modrinth's CDN in `Range` pieces, each on a connection of its own, written into the file as
    they come, and checked by SHA-1 as usual. Pieces start at 8 KB and adapt: a stalled piece sets the size a little
    under what one connection carried (down to 1 KB), pieces that come whole grow (up to 4 MB), and every two minutes
    they try past that limit again in case the network changed.
  - Two to six connections at once, three at first; one that does not open while others are open means fewer, for ten
    minutes.
  - Of Modrinth's answers only `/version_files` is split (16 files per request). Other large answers (a project's full
    version list, Fabric's list of game versions) still come whole: they wait for each read as long as ever and are
    asked once more when they stall, but on such a network they may not come.
  - "Progress" says in plain words why the speed is what it is right now.
  - After ten minutes of pieces as big as an ordinary download's, without a stall, it switches itself off.

  Turned off in Settings, a file that broke off on every try offers to turn it back on next to its reason.
- **Files from elsewhere.** For a file Modrinth does not know, Modivi shows the homepage from the jar's own metadata.
  It opens `https://` links only.

## Mod loaders

| Loader | Mod metadata | Loader updates |
|---|---|---|
| Fabric | `fabric.mod.json` | Installed by Modivi, as the Fabric installer does it: a version JSON plus the launcher profile switch |
| Quilt | `quilt.mod.json` (Fabric mods too) | Same as Fabric |
| NeoForge | `META-INF/neoforge.mods.toml` | Modivi tells you when one is out and links to the site. The installer patches the game, so you run it yourself |
| Forge | `META-INF/mods.toml` | Same as NeoForge |

- Version ranges are read the way each loader reads them: Fabric's SemVer predicates, and Maven ranges for Forge and
  NeoForge.
- Jar-in-jar dependencies are included.
- In the official launcher the loader is recognised by the version's JSON, so a renamed version is recognised too.
- A Fabric or Quilt version whose name is not the one its installer gives may have its own JVM arguments and libraries.
  There Modivi replaces only the loader's own libraries in the version's JSON and leaves the rest, as one change you can
  undo. If the loader's libraries in that file are not the ones its installer puts there, Modivi changes nothing and says
  so. If the loader comes from another version made by hand, it links to the installer's site instead.
- Forge for Minecraft 1.12 and older is recognised. The name, version, authors and description of its mods come from
  `mcmod.info`. Modivi does not know what those mods depend on; it still finds damaged files and mods for another loader.
- Fabric is the most tested loader.

## Other launchers

Modivi also finds the instances of four other launchers. **Which installation to show** (the game's name on the main page, or
above **Play** on every page) lists them under the official launcher's game versions, each launcher under its own
heading, the ones played last first, each with its version, when it was played and its work in the queue; with more
than six games it has a search:

| Launcher | Where the instances are | Game version and loader are read from |
|---|---|---|
| Prism Launcher | `instances/` in its data folder (`%APPDATA%\PrismLauncher`), or the folder set in `prismlauncher.cfg` | `mmc-pack.json` of each instance |
| Modrinth App (Windows only) | `profiles/` in its data folder (`%APPDATA%\ModrinthApp`, or the one moved to in its settings) | its database `app.db` (SQLite), opened read-only with the SQLite that comes with Windows (`winsqlite3.dll`), so the exe carries no SQLite of its own |
| CurseForge App | `Instances/` in its modding folder: `%USERPROFILE%\curseforge\minecraft` on Windows, `~/Documents/curseforge/minecraft` on macOS and Linux | `minecraftinstance.json` inside each instance (`gameVersion`, `baseModLoader`) |
| ATLauncher | `instances/` next to ATLauncher: `%APPDATA%\ATLauncher` (its Windows setup), `~/.local/share/atlauncher` (its Linux packages), `ATLauncher.app/Contents/Java` on macOS | `instance.json` inside each instance (`id`, `launcher.loaderVersion`) |

- Checks, updates, settings, crash analysis, worlds, sharing and undo work as with the official launcher.
- What the launcher manages stays with it: the loader version, the game's memory and moving to another game
  version are changed in that launcher. Modivi says where instead of offering a button. **Play** opens that
  launcher (CurseForge App: on Windows only).
- Modivi reads `mmc-pack.json`, `instance.cfg`, the Modrinth App's database, `minecraftinstance.json` and
  `instance.json`, and never writes to them. Prism's records of the mods are the exception, see below.
- Its own data for an instance (backups, the journal, caches) lives in `modivi/` inside that instance's game folder,
  so it moves and goes away with the instance. The settings stay in `.minecraft/modivi/`.
- **Prism Launcher's records.** For each mod and pack it installed, Prism keeps a small file in `.index` next to them
  (`mods/.index/sodium.pw.toml`; for shader packs, in `shaderpacks/` itself): which file it is, from which site, which
  version. A record whose file is gone is deleted by Prism, and the mod then has no source there. So Modivi changes the
  record together with the file: on an update, another version, a removal and an installation, and undo brings both
  back.
  - Only what became different is changed. The record's name, fields Modivi does not know and Prism's **Lock Updates**
    stay. A mod from CurseForge replaced with a file from Modrinth is recorded as coming from Modrinth.
  - A mod installed by Modivi gets a record as if Prism had installed it. A file Modrinth does not know gets none, and
    none are made when metadata is turned off in Prism's settings.
  - A record that cannot be read is left as it is, and the mod is updated all the same.
  - Prism may be open meanwhile: its **Mods** page picks the change up by itself. Now and then Prism leaves the version
    column of a changed mod empty until it is restarted; the record is right even then.
- **Their own mod lists.** CurseForge App keeps a list of the mods it installed (`installedAddons`), and ATLauncher
  one in `instance.json`. When Modivi updates or switches off a mod, these lists no longer match the folder.
  ATLauncher's code shows it notices: on its next scan it drops files that are gone and adds new ones as added by
  hand. How CurseForge App reacts is not checked. ATLauncher switches mods off by moving them to `disabledmods/`;
  Modivi does not show the mods in that folder.
- **Tested:** the Modrinth App with a real Fabric 26.3 instance: its version, loader and mods are read correctly, and
  its content list followed Modivi's changes within seconds without putting old files back. Prism Launcher 12.0.0 on
  Windows with a test instance, closed and open: updates, undo, removal and a mod recorded as CurseForge's. The game
  was not started there. CurseForge App and ATLauncher are tested only with test folders laid out the way they lay
  them out (the formats were taken from ATLauncher's source code, from the Modrinth App's importer for both, and from
  real `minecraftinstance.json` files), so how they react to changed files is not checked yet.
- **Not supported yet:** the Modrinth App on Linux and macOS; a CurseForge modding folder moved in its settings. A
  portable Prism, MultiMC or ATLauncher instance, or a moved CurseForge one, is not found by itself, but opens when
  its game folder is passed on the command line.
