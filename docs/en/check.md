[Русский](../ru/check.md) · [Back to README](../../README.md)

# My game: the pre-launch check

The main page says whether the game will start, names each problem in one sentence and puts the button that fixes it
beside it; where Modivi cannot fix a problem itself (a mod made for another game version with no version for this one, a
dependency not found), the button turns that mod off instead. **Fix everything** fixes them all, and lists such mods
unticked in its question. It finds duplicate mods, missing dependencies and versions out of range,
mods for another game version or loader, declared and known incompatibilities, broken settings files and a launcher
about to start the game without your mods. Before a change would leave a world without one of its mods, it names that
world.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../screenshots/en-fix-all.webp">
  <img src="../screenshots/en-fix-all.gif" alt="The main page: one problem, the settings file of the Zoomify mod is broken; Fix everything puts back its last good copy, and Everything is ready to play" width="960">
</picture>

Below the problems is **Just so you know**: unneeded libraries, mods that are not from Modrinth, abandoned mods and other
small things that do not stop the game from starting. **Fix everything** leaves them alone; what is not needed can be
ticked and removed in one go.

## The checks and their fixes in detail

- One verdict on the main page, whether the game will start, plus the number of problems and a **Fix everything**
  button (**Fix** when there is one problem).
- **One cause, one card.** Five mods that lack the same library, or six mods made for another loader, are one problem
  with one button; the card names the mods it concerns, and each of them is marked in **My mods**. Only what that button
  fixes completely is joined. When mods ask for different versions of one library, Modivi reads its versions on Modrinth
  and offers the one that suits most of them; a mod it does not suit gets a card of its own. A button that switches off
  or removes several files shows them first, with ticks.
- What it detects:
  - duplicate mods;
  - missing dependencies;
  - dependency versions out of range; on Forge and NeoForge also those of optional dependencies, where the loader does
    not start the game because of them (see below);
  - mods built for another game version or another loader;
  - declared incompatibilities (`breaks` / `incompatible`, and those Modrinth lists);
  - incompatibilities the mods do not declare (see below);
  - files the game ignores in `mods`, `resourcepacks` or `shaderpacks`: an archive, an unfinished download, a jar in
    the wrong folder;
  - a resource pack made for another game version that is on and that the game will switch off when it starts;
  - settings files in `config/` that no longer parse;
  - a launcher about to start another installation than the one Modivi checks (see below).
- Mods are read as the game's own loader reads them. A jar made for several loaders is judged by its description for
  this one. Changes a modpack's author made to the mods' rules count too (`config/fabric_loader_dependencies.json`,
  `config/quilt-loader-overrides.json`, `dependencyOverrides` in NeoForge's `config/fml.toml`), and with Sinytra
  Connector installed, Fabric mods on Forge and NeoForge are not reported as made for another loader.
- **An optional dependency of a wrong version.** A mod can work without another mod and still ask for a certain version
  of it when it is installed. With a version out of that range NeoForge does not start the game; nor does Forge from
  36.1.10 to 53.0.11, while a newer Forge does. The rule was read in the loaders' code. The fix: install a version that
  fits, update the mod that asks for it, or switch one of the two off. The same is checked before an install and before
  an update.
- **Mods packed inside other mods.** Forge and NeoForge check their requirements too, and do not start the game when one
  is not met, so Modivi counts them as those of the file they are in: "Forgified Fabric API" itself accepts NeoForge
  21.1.169, but most of its modules ask for 21.1.262. When several files carry the same mod, the loader takes the newest
  copy, and only its requirements count; when the newest is in several of them, it may take any, so the requirements of
  each count. Fabric and Quilt leave out a packed mod that does not fit, and the game starts.
- **NeoForge for 1.20.1** also runs mods made for Forge, so for that version they count as compatible, and search,
  updates and missing mods take Forge builds too. Where a mod has a NeoForge build, that one is taken. In the official
  launcher this version calls itself Forge (`1.20.1-forge-47.1.106`); Modivi tells it from Forge by the libraries in its
  version file.
- Each problem has its own fix:
  - remove the older copy;
  - download the missing mod from Modrinth;
  - update;
  - switch a mod back on;
  - put back the last good copy of a broken settings file;
  - select the right installation in the launcher.
- **Just so you know.** What does not stop the game from starting is kept in a block of its own and is not counted as
  a problem. Closed, the block says what there is and how many; open, it has the notes in groups:
  - libraries no mod needs any more: those that call themselves a library in their own file, or that you marked as one;
  - files that are not on Modrinth; more than five are folded into one line with their number and a button that shows
    them;
  - mods abandoned by their authors;
  - the rest: two mods whose author advises against using them together (`conflicts`, `discouraged`: the loader only
    warns of it), a folder inside `mods`, a text or system file there, a new loader version, a resource pack that is on
    but whose file is gone (the game takes it off its list itself), a pack made for another game version that is off, a
    pack on top of another pack, a server-only mod.

  Rows with something to remove have a tick box. The ticked files go to the backup as one change, and one **Undo** brings
  them all back; for several files Modivi asks first. Where there is something else to do, the row has a button for
  it: update, find similar mods or open the mod's site. The row itself opens the mod's page.
- **Incompatibilities the mods do not declare.** A small list built into the executable (`data/known.txt`, no
  network) covers documented pairs that the mods' own metadata does not mention: OptiFine with Embeddium, Rubidium
  or Oculus; Indium with Sodium 0.6 and newer; VulkanMod with Sodium, Iris or Embeddium. Each entry cites its source
  (the mod's README, wiki, FAQ or its author on the issue tracker), and each problem has a button that switches one of
  the two mods off. OptiFine is recognised by its classes, as OptiFabric finds it; this has not been tried with a real
  OptiFine jar yet.
- **Which installation the launcher will start.** The official launcher has no "selected installation" field: it
  opens with the installation whose `lastUsed` in `launcher_profiles.json` is the newest (read from the launcher's own
  UI code, version 3.43, Microsoft Store build), and writes `lastUsed` when you press Play.
  - If that installation is not the game Modivi checks (for example, "Latest release" was played last), the main
    page says "The launcher will start the game without mods". "Latest release" and "Latest snapshot" are resolved
    through the launcher's own copy of Mojang's version list in `versions/`.
  - The fix gives the checked game's installation the newest `lastUsed` (or adds one), only while the launcher is
    closed; the old file goes to the backup. While the launcher is open, Modivi says how to pick the installation by
    hand, in the launcher's own words.
  - An installation with its own "Game directory" (`gameDir` in `launcher_profiles.json`, written only when set;
    read from the launcher's UI code, version 3.44.1) is a separate installation in Modivi: its mods, settings and
    worlds are in that folder, its versions, libraries and assets stay in `.minecraft`. Play, the game's memory and a
    new loader act on that installation by its key, and never on another installation of the same version.
  - Not verified against a running launcher: the classic (MSI) launcher is expected to behave the same (same core and
    UI code); on Linux the "launcher is open" check has not been tried with a real launcher.
- **Worlds.** Modivi reads which mods each world was last played with:
  - Fabric API 26.3+: `data/fabric/registry_entries.dat`;
  - Forge: the block/item/entity registries in `level.dat`;
  - NeoForge: the loaded mod list in `level.dat`. Only mods whose jar ships blockstates, item models or entity
    textures count.

  A world opened without one of its mods loses that mod's blocks and items for good. So before you switch off or
  remove such a mod, Modivi names the worlds at risk (for example, "You played with Macaw's Furniture in Island:
  without it, everything from it there will be gone"). A world that already lacks a mod is flagged on the main page,
  with a button to switch the mod back on.
