[Русский](../ru/game-and-mods.md) · [Back to README](../../README.md)

# Game and mods

The tools under **More → Game and mods**:
- **Is the game slow?** Mods for speed that fit this game, what gets in their way, render distance by the
  computer's memory, and how much memory the game may take.
- **Keys.** Actions of the game and of mods that share one key, and rebinding without starting the game.
- **Mod settings.** The settings files of mods and shader packs, edited without starting the game, with a check before
  saving and a way back for a broken file.
- **New game version.** Which mods are ready for another game version, waiting for the ones that are not, the move as one
  change, or the new version beside the old one (Fabric, Quilt).

<p>
  <img src="../screenshots/en-speed.webp" alt="Is the game slow?: shaders in the way, render distance by the computer's memory, memory for the game, and mods for speed to install" width="49%">
  <img src="../screenshots/en-keys.webp" alt="Keys: two actions of two mods on B, each with an Another key button" width="49%">
</p>

## Is the game slow?

One screen with what usually helps, reached from **More** and, while it can help, from the main page (a mod loader
is there and Sodium or Embeddium is not on, or two mods get in each other's way):

- **Mods for speed that are not installed yet.** Only well-known, widely used ones: Sodium, Lithium, FerriteCore,
  ModernFix, ImmediatelyFast, Entity Culling, More Culling, Dynamic FPS, BadOptimizations, C2ME, ScalableLux, and for
  Forge and NeoForge Embeddium and Canary where Sodium and Lithium are not available.
  - Availability is not taken from memory: when the screen opens, Modrinth is asked for each candidate's builds for
    this exact game version and loader. The answer is kept for the session.
  - The newest fitting build is what gets installed, so that is the one checked: a mod whose newest build is an
    alpha is offered only when alphas are enabled in the settings; betas are offered and labelled as such.
  - Mods for the same job are alternatives: only the first available one is offered (Sodium, else Embeddium;
    Lithium, else Canary), and none if one of them is already installed. A renderer is not offered next to OptiFine,
    nor a mod that declares an installed mod incompatible (or the other way round).
  - A known mod that is installed but switched off is offered to be switched on instead of downloaded again.
  - Before a mod goes in, it is checked against the mods and the loader already there, as one from the catalog is. If the
    game would not start with it, a question says why; otherwise it is installed at once.
  - On macOS also Slipstream and GLA (macOS 15.4 or later; part of GLA's code is closed, so **Install all**
    leaves it out), but not next to a mod that draws through Metal itself (Metallum, MetalRender, Pure Metal).
- **What gets in the way,** each with a button that fixes it:
  - OptiFine together with Sodium, Embeddium, Rubidium, VulkanMod, Iris or Oculus: turn OptiFine off;
  - two mods for the same job (Sodium and Embeddium, Lithium and Canary or Radium, ScalableLux and Starlight): turn
    the second off;
  - shaders switched on: turn them off to try without.
- **Render and simulation distance** (`renderDistance`, `simulationDistance` in `options.txt`) by the computer's
  memory: up to 4 GB: 6 and 5 chunks; up to 8 GB: 8 and 6; up to 16 GB: 12 and 8; more: 16 and 10. This is a rough
  guide (memory says how big the computer is, not how fast its GPU is), so Modivi only ever lowers values. One button
  writes both lines; the rest of `options.txt` stays byte for byte, and the change can be undone.
- **Memory for the game,** the same card as in the settings: how much the game may take now, how much the computer has,
  and how much to give. No more than half of the computer's memory is offered. Modivi asks before the change, and it can
  be undone in **What Modivi changed**. More memory helps only when the game runs short of it: it freezes in jerks or
  crashes. For other launchers' instances the card says that the memory is set in that launcher.
- **Network:** only while this screen is open, and once per game version, loader and update channel.

## Key conflicts

Every mod that adds a key binding stores it in the game's `options.txt` next to the game's own
(`key_<action>:<key>`). When two actions share a key, one press triggers both. Even the defaults clash sometimes:
Emotecraft and Xaero's Minimap both put an action on B (the emote wheel and a new waypoint). Modivi finds these and
lets you give one of them another key.

- **Names, as the game shows them.** Actions are named from the language files in the window's language: the game's
  own (English from the game's jar, other languages from the launcher's asset store) and the mods' own
  (`assets/*/lang/<code>.json`, English as a fallback). The jar whose English file has the action is the mod it
  belongs to, so translation packs do not take over other mods' actions. Names are worked out in the background after
  each check and reused while the mods, the game version and the language stay the same.
- **Only real conflicts are reported.** Keys shared on purpose are listed apart with the reason, and the main page
  does not mention them:
  - F3 combinations (`key.debug.*`) work only while F3 is held, so they are left out;
  - the game's actions for Creative or Spectator mode only (saving and loading hotbars, the spectator menu);
  - a mod's helper on Shift or Ctrl next to the game's sneak or sprint (Jade's details, Carry On), held together by
    design;
  - two actions of the same mod (one usually works in a menu, the other in the world);
  - the game's own pair: F3 opens the debug screen and starts the F3 combinations.

  Everything else on one key and modifier is a conflict: two mods, a mod and the game, or two of the game's actions.
  With Forge and NeoForge a key held with Shift, Ctrl or Alt counts as a different key (`key.keyboard.j:SHIFT`).
- **Rebinding:** press the new key (keyboard, middle or side mouse button, or Shift, Ctrl or Alt alone). The key is
  taken by its position on the keyboard, the way the game stores it, whatever the layout. Modivi says whether the key
  is free and what already uses it, and offers a few free keys, including ones a window cannot capture, such as the
  keypad. "No key" unbinds the action.
- **Writing `options.txt`:** only the changed line is rewritten; every other line and the line endings stay as they
  were, and a file that is not UTF-8 is not touched. The old file goes to the backup, so the change can be undone.
  Nothing is written while the game is running, since the game rewrites `options.txt` when it closes.

![The settings of the example mod Soft Zoom in Modivi: the file in a side list, number fields, switches and a text field](../screenshots/en-mod-settings.webp)

## Mod and shader settings

- **Mod settings without starting the game.** Modivi reads the files in `config/` (up to four folders deep, up to
  2 MB each):
  - JSON, JSON5 and JSONC (comments, trailing commas, unquoted keys, single quotes);
  - TOML;
  - Java `.properties`;
  - YAML, the plain kind: nested `key: value` lines. Lists, `[…]`/`{…}` values, `|`/`>` texts, anchors and
    aliases, YAML 1.1 words such as `yes`/`on`, files with tabs in the indentation and files of several documents
    are not edited (the file as text still shows them);
  - recognised by their content, not their name: FTB's SNBT (`.snbt` with `# Default:` comments; quest data is
    skipped), plain HOCON (`.conf`: BlueMap, LuckPerms), old Forge `.cfg` (`B:name=true` in `category { }`), and
    `key = value` / `key: value` lines in `.cfg`, `.txt` and `.ini` (Xaero's mods, BadOptimizations, JEI). Files of
    these kinds that Modivi cannot read fully are shown as text only and are never reported as broken; files that
    are not settings (shader caches, a mod's data lines, lists of numbers) are not listed.
- **Controls:**
  - the files and their sections in a side list; Ctrl+F searches names, files, keys and comments;
  - values get switches, number fields and text fields;
  - a slider appears where the comment gives a range (`Range: a ~ b`), a drop-down list where it gives
    `Allowed Values`, and a reset button where it gives a `Default Value`;
  - search covers names, keys and descriptions.
- **Names and descriptions** come from the mod's own language files (`assets/*/lang/<code>.json`, in the window's
  language, then English). Failing that, they come from the comment in the file or from the key itself
  (`showFoodValues` becomes "Show food values").
- **Edits are minimal:**
  - only the characters of the changed value are replaced; comments, line order and line endings (CRLF/LF) stay
    as they were;
  - the result is parsed again before writing, and a file that would not read back is not written;
  - files that are not UTF-8 are shown read-only, so their characters cannot be damaged;
  - service keys starting with `_` are hidden, and `__comment` is shown as a note on the file.
- **As text:** any settings file can also be edited as plain text, with syntax colouring (keys, strings, numbers,
  booleans, comments, TOML sections). The controls and the text are one draft; known formats are checked as you type.
- **Before saving** the old and new values are listed, and single edits can be taken back. If another program changed
  the file meanwhile, the two versions are compared, and checked values can be carried over to the new text. If
  reading or writing fails, the draft stays.
- **Shader packs, as in Iris and OptiFine:**
  - options are read from the pack's sources: `#define` with a `[...]` list of values, `#ifdef` / `#if` toggles,
    `const ... // [...]`;
  - screens, sub-screens, columns, sliders and profiles come from `shaders/shaders.properties`, names from
    `shaders/lang/<code>.lang`;
  - the pack can be a zip or a folder;
  - the choice is written to `shaderpacks/<pack>.txt` the way Iris writes it: only values that differ from the
    defaults, and lines the pack does not know are kept.
- **Saving** is an ordinary change:
  - first a window lists every changed setting with its old and new value, each with a **Put back** button, and
    warns that an unsuitable value can break the mod or stop the game from starting. Its **Save** button unlocks
    after three seconds, so a slider moved by accident gets noticed;
  - the old file goes to the backup with the journal, and the new one is written to a temporary file first and then
    moved into place. It can be undone in the history of changes.
- **Broken settings files.** A config file that does not parse can stop the game from starting.
  - On every check Modivi keeps the last readable copy of each settings file in `.minecraft/modivi/config-good/`.
    A file whose size and modification time have not changed is not read again.
  - A broken file is a problem on the main page, fixed with **Put back as it was** (the last good copy). If there is
    no copy, **Reset the settings** moves the file to the backup, and the mod writes a new one on the next start.
  - The mod's settings screen gives the cause in plain words (for example, "a comma is missing between settings")
    and the line. A third option, **Fix by hand**, opens the file as text with that line highlighted.

## Moving to a new game version

- **Readiness for a target version.** Each mod falls into one of four groups:
  - a build for that version is out;
  - it will most likely run as is;
  - it is not ready yet;
  - unknown: Modrinth does not know the mod, so its author's site is the place to look.

  A mod whose own build is out, but whose required library is not, counts as not ready, and the page names the library.
  For Fabric and Quilt, checking a version also reads the new files themselves: a library that used to be inside another
  mod and is now a mod of its own is named and comes along with the migration.
- **Waiting for a version.** **Wait for** keeps the mods you will not move without; My game then shows how many are ready
  and which are still missing, and offers the move once all of them are out:
  - ticked at first are the mods that are not ready, except the ones with no update for over a year. Libraries are not in
    the list: a mod counts as ready together with the libraries it needs. Mods that Modrinth does not know are named: nothing
    can be found out about them;
  - a loader that is not out for that version yet, a newer version that came out meanwhile and a mod removed since are
    all taken into account. The next version of Minecraft can be waited for before it exists;
  - while you wait, and only then, Modivi asks Modrinth and the loader's site at most once a day, when it is open. There
    are no notifications outside its window, and nothing is added to autostart. If a site does not answer, the last answer
    stays with its age;
  - the wait is kept in `wait.json` in that game's `modivi` folder. It ends by itself once the game is on that version.
- **One-click migration** with Fabric and Quilt, as one change you can undo:
  - installs the loader for the new version and switches the launcher profile, keeping its memory setting;
  - updates what has a new build;
  - disables what declares it will not run there;
  - downloads everything first and reads the files whole. If something did not download, or there is a problem the page
    had not mentioned, the game stays on its version and the cause is named.
- **Worlds are copied first.** A world opened in a newer version no longer opens properly in the old one. The question
  before the migration lists this game's worlds with ticks, their sizes and the free space; a world unchanged since its
  last copy is not ticked. The loader and the mods change only once every ticked copy is ready and checked. If a world
  cannot be copied, the migration does not start: a window names the world and the reason, and trying again does not
  repeat the copies already made. When there is not enough room, the window says so beforehand and cannot be confirmed.
- **Undo with the worlds.** Undoing the migration offers to put back, from those copies, the worlds opened since in
  another version. The present worlds go to the backup, so this undo can be undone too. With several entries of What
  Modivi changed chosen at once the worlds stay as they are, and the window warns about it.
- **The new version beside the old one.** The question before the migration offers **Install alongside** instead: a
  separate installation with its own folder. The old game is only read, nothing in its folder changes.
  - It takes copies of the ticked worlds, the game settings and the server list, mod settings, resource packs and shaders,
    and the maps, waypoints and schematics that mods keep outside the worlds. Screenshots, logs and mods that are switched
    off stay in the old game. The copies are real files, not links: from then on they are different worlds.
  - Mods with a build for the new version are downloaded, those that will most likely run are copied, and the rest are not
    put in. The window names them and the worlds that will lose their items. If you leave **Wait for them** ticked, My
    game of the new installation shows when they are out and installs them.
  - The window shows how much room everything takes and how much is free. Without enough room it cannot be confirmed. Both
    the game and the Minecraft launcher have to be closed; for Prism Launcher, only the game.
  - Everything is copied aside first. Once the copies are complete, the installation appears in the launcher and the copies
    are put in place. The Minecraft launcher has to be closed at that moment: if it was opened, Modivi waits. If copying
    fails or is stopped, no installation is left behind.
  - The mods are downloaded last, into a game that is already complete. If the download is stopped or Modivi is closed, My
    game of the new installation offers to install the rest.
  - Undoing it takes the whole new folder to the backup. The window names the worlds played there since.
  - It works for Fabric and Quilt in the Minecraft launcher and in Prism Launcher. The Modrinth App, the CurseForge App and
    ATLauncher make a new instance themselves, and Modivi does not install the Forge and NeoForge loaders.
- A version whose name is not the one the Fabric or Quilt installer gives is not migrated: its own JVM arguments and
  libraries would be lost.
- A game without a mod loader needs no migration: the page says to choose the new version in the launcher itself.
- The worlds that hold items from mods being disabled are named in advance.
- For other launchers' instances, and for Forge and NeoForge, the page shows readiness and the wait, but not the migration:
  the launcher or the loader's installer changes the version.
