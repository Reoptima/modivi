[Русский](ARCHITECTURE.ru.md) · [Back to README](README.md)

# Architecture

## Build from source

You need stable [Rust](https://rustup.rs) (Modivi is built with 1.98), plus:
- **Windows:** the MSVC toolchain and the Windows SDK. The Visual Studio Build Tools, "Desktop development with C++"
  workload, provide both.
- **Linux:** `libssl-dev pkg-config libxkbcommon-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev` (Debian
  and Ubuntu names).
- **macOS:** the Xcode command line tools.

```
cargo build --release
cargo test                          # offline tests
cargo test -- --include-ignored     # plus the ones that use the network (Modrinth, loader metadata)
```

The Windows exe that is released has the C library in it (`RUSTFLAGS="-C target-feature=+crt-static"`), so it opens
without the Visual C++ Redistributable. The test `only_libraries_every_windows_has` keeps it to the libraries that come
with Windows.

**GitHub Actions** ([workflow](.github/workflows/build.yml)):
- builds and tests on Windows, Linux and macOS; started by hand, on one of them if asked;
- a `v*` tag creates a draft release with all three builds and their SHA-256 checksums; the tag must name the version in
  `Cargo.toml` (`v0.1.0` for 0.1.0), and one with a hyphen (`v0.1.1-beta.1`) makes a pre-release;
  between releases `dev` has the next one's version with `-alpha` (`0.1.1-alpha`), changed before the tag;
- on macOS runs `macos/build.sh`, the same script as on a Mac at hand: it builds for Apple silicon, puts `Modivi.app`
  together from `macos/` (`Info.plist`, and what macOS says when it asks about the network and folders, in every
  language) and the icon painted by `app_icon.rs`, signs it whole, ad hoc, and packs
  `dist/Modivi-macos.zip` (Modivi updates itself from it) and `dist/Modivi-macos.dmg` (for people).

**Publishing a release that Modivi offers:** Modivi sees only published releases, in a public repository; the draft is
published by hand. A release marked as a pre-release is offered only to players who chose betas in the settings, so that
mark must stay on a beta when it is published. An article in `news/<version>/` goes into that version and the ones after
it: a beta (0.2.0-beta.1) does not have the article for 0.2.0 yet.

**Direct3D when OpenGL does not start (Windows):** the exe carries two libraries of ANGLE, packed (`vendor/angle/`, with
where they come from and their SHA-256). A start whose window OpenGL refused starts the exe again with `--direct3d` and
waits for one word from it through its output: the window is drawn, or why it is not. Only that second process unpacks the
libraries into `modivi/direct3d/`, holds and checks them, asks for OpenGL ES 3.0 and tells `glutin` to take them. The mark
is for that one start: whatever Modivi opens later begins with OpenGL.

**Platform differences:**
- **Detecting the running game:**
  - Windows: the game's jar or a mod file is locked by another process;
  - Linux: a Java process whose working directory (`/proc/*/cwd`, compared by inode) is the game folder — Prism
    Launcher passes the folder only this way — or whose `/proc/*/cmdline` names a path in it (`--gameDir`, the
    libraries; `..` is resolved);
  - macOS: the same as on Linux; the system tells the command line (`sysctl`) and the working folder (`libproc`).
- **Quitting on macOS:** Cmd+Q and "Quit" ask about unfinished work, as the window's close button does (`os/mac.rs`).
- **Total RAM:** `/proc/meminfo` on Linux, `sysctl hw.memsize` on macOS.
- **Reduced motion:** animations follow the system setting (Windows "Animation effects", macOS "Reduce motion",
  GNOME `enable-animations`), the spinners and the message at the bottom too.
- **System language:** from the environment on Linux, from the languages chosen in macOS (`AppleLanguages`).

## How it works

- **Library detection.** A mod counts as a library if any of these holds:
  - it marks itself as one (Mod Menu's `library` badge);
  - Modrinth tags it only as *library*;
  - Modrinth tags it as *library* and other mods depend on it.

  A wrong guess can be overridden by hand.
- **Add-on detection.** A mod counts as an add-on if:
  - it names its parent mod (Mod Menu); or
  - it requires a non-library mod by the same author, or one with a similar name.
- **"Most likely"** (will run on the new version) only means the author set no upper bound on the game version. It is
  not a promise.
- **Migration** disables only mods that declare they will not run on the target version and have no build for it on
  Modrinth.

## Code map

Every module and what it does.

| Path | What it does |
|---|---|
| `src/main.rs` | App state, the window's frame (side menu, page, what is drawn over it), putting changes in the queue and starting its tasks (`Msg`, `App::spawn` / `App::run`) |
| `src/start.rs` | What the command line gives, one window to a game folder (`modivi/open.lock`), and the next start when the window does not open: without the graphics card chosen, then (Windows) through Direct3D |
| `src/no_window.rs` | The message when the window does not open. On Windows: the cards and drivers, the system's error and the one thing to do, asked only then |
| `src/own_crash/` | An error of Modivi itself: the report the panic hook writes (`mod.rs`) and the line about it on the first page (`view.rs`) |
| `src/place/` | Modivi in the Start menu and where its own file lies (Windows): what is there now, the shortcut (`os::shortcut`), the file moved to the folder the installer uses, the old one deleted once the new one has drawn its first frame (`mod.rs`); the offer, the question and the settings' part (`view.rs`) |
| `src/apply.rs` | Changes to the player's files: each `Fix` done, with what it takes to undo it; nothing is deleted. A batch in order (the loader first, mods six at a time), its journal after every fix. `Fix::Foreign`: a mod not from Modrinth, scanned by the antivirus before it reaches `mods` |
| `src/stage.rs` | A batch that puts in or replaces mods: all of it downloaded, read whole and checked before anything goes in; mods that need each other go in all or none |
| `src/queue.rs` | The queue of changes: tasks (a batch each) with the game they are for, one at a time; their files as they come, waiting for the game to close or for the internet, **Stop**; what is left from last time |
| `src/screens/queue.rs`, `queueflow.rs` | The line above the page and **Details**: what is being done and how far, each file, what waits, what is done; a row's state in the lists; the question on closing; the card for work left from last time |
| `src/screens/games.rs` | **Which installation to show**: the official launcher's versions and other launchers' games, the ones played last first, with each one's work in the queue |
| `src/game/scan.rs`, `model.rs` | Scanning the game folder; what is known of it once read: files, problems, the game itself (`Profile`), the whole `Report` |
| `src/game/version_file.rs` | What a launcher version starts: the game version and the mod loader, read from the version's JSON and those it inherits from |
| `src/game/checks.rs` | The checks (one function per kind of problem), dependency graph, readiness and migration plan |
| `src/game/classes.rs` | Which classes a jar has and which of other mods' its code calls: what an update would take away from them, and what a new version needs that is not there yet; kept by SHA-1 |
| `src/game/together.rs` | Which updates and new mods go in as they are, which only together, which not for now and what is in the way, and which mods come along with them |
| `src/game/moving.rs` | A move to another game version worked out by the new files themselves |
| `src/game/causes.rs` | Problems with one cause joined into one card, and the version of a lacking mod that suits most of its users |
| `src/game/jar.rs` | Reading inside jars and zipped packs: mod and resource pack metadata (of a jar for several loaders, the description the game's own loader reads), the language files of the game and of mods |
| `src/game/amend.rs` | What a game changes in the mods' own rules: Fabric Loader's, Quilt's and NeoForge's override files, Fabric mods run through Sinytra Connector; the rules of mods packed inside others on Forge and NeoForge |
| `src/game/popular.rs` | A test run by hand: popular modpacks read as game folders, to look for false alarms |
| `src/game/version.rs` | Version numbers and the rules mods write about them (Fabric and Quilt, Forge and NeoForge Maven ranges), which of two copies is newer |
| `src/game/variants.rs` | A project's versions as the versions window shows them: one line per number, re-uploads once, the files of one number as its variants (told apart by the version's name), the one **Install** takes |
| `src/game/crash.rs`, `crash_cause.rs`, `fabric_error.rs` | Crash reports, game logs, JVM crashes, suspects, grouping, what changed, suggestions; the error behind the one a report names, from the report or the log of the same launch; Fabric's refusal to start, read from its own message |
| `src/game/care.rs`, `data/known.txt` | Pinned versions, incompatibilities the mods do not declare, abandoned mods and similar ones |
| `src/game/ahead.rs`, `src/screens/ahead.rs` | How many updates go in, counted before anyone asks, by the same `together.rs`; when that is done, and when the game is read again: Modrinth's answer is old, or the files were changed by others |
| `src/game/install.rs` | What installing brings: the fitting versions of the mods asked for and all they need; reckoned with `together.rs`, once more with a newer loader if the one here is too old; another version of the mod that needs nothing here changed |
| `src/game/dropped.rs` | Mod files dropped onto the window: recognised on Modrinth, reckoned with `together.rs` like any new mod, then copied in |
| `src/game/options.rs`, `keys.rs`, `keys_view.rs`, `speed.rs` | Reading and editing `options.txt`; key conflicts and rebinding (the screen is `keys_view.rs`); "Is the game slow?" |
| `src/game/changes.rs` | Enabling and disabling, backups, the journal and undo |
| `src/game/doing.rs` | What a change is about to do, written down first: one that was broken off is known and can be finished or undone |
| `src/game/intact.rs` | Writing over a file of the player's: whole, with its links and rights kept |
| `src/game/rollback.rs`, `src/screens/replacement.rs` | Going back to an earlier release of a mod: which one, the check before each replacement; the window that shows the version change, from a problem, a mod's page or the versions window |
| `src/game/enable.rs` | Switching a disabled mod back on for missing dependencies, only once its whole file is shown to fit |
| `src/game/prefs.rs` | Modivi's own folders and its settings file `settings.json` |
| `src/game/config/` | Mod settings files: parsing and minimal edits (JSON, JSON5, TOML, `.properties`, plain YAML, SNBT, HOCON, old Forge `.cfg`, `key = value` lines told by their content), hints from comments, names from the mod's language files, broken files and their last good copies |
| `src/game/shaders.rs` | Shader pack options (sources, `shaders.properties`, language files) and `<pack>.txt` |
| `src/game/space/` | Disk space: counting with a folder-time cache, what each folder is (mods' caches with their sources), freeing, mods' settings that fill the disk, one world's parts |
| `src/game/server.rs` | The server check: `servers.dat`, the Server List Ping, Forge mod lists, SRV lookups |
| `src/net/mod.rs`, `modrinth.rs` | The one connection setup and why an answer did not come; Modrinth (SHA-1 lookup, updates, downloads, removed files, its last answer kept for when it does not answer) |
| `src/net/peeks.rs` | What new versions' files say of themselves, read once and kept by SHA-1; how much may be read ahead |
| `src/net/download.rs` | One file into a `.part`: tried again, carried on with `Range`, checked by SHA-1; why it did not come |
| `src/net/loaders.rs` | The mod loaders' own servers: newest versions, the game's versions as Fabric lists them, Fabric API from Fabric's Maven |
| `src/net/update.rs`, `update_view.rs` | Updating Modivi itself: the release check, the download with SHA-256, swapping the exe; the note, the window and the settings' part |
| `src/launcher/official.rs` | The official launcher: its profiles, Fabric or Quilt versions installed the way their installers do it, a new loader put into a version made by hand, the game's memory |
| `src/launcher/others.rs` | Prism Launcher, Modrinth App, CurseForge App and ATLauncher instances: finding them, their game version and loader, a read-only SQLite reader over `winsqlite3.dll` |
| `src/launcher/prism.rs` | Prism Launcher's records of the mods and packs (`.index/*.pw.toml`): read, changed and put back together with their files |
| `src/launcher/starter.rs`, `starter_view.rs` | The first start's game version, which installation the launcher will start, and its installations with a game folder of their own |
| `src/launcher/quiz.rs`, `quiz_view.rs` | Pick mods: the sets with who needs each mod, what is installed already, what to offer, the batch; the page and the offer on the main page |
| `src/world/mod.rs`, `map.rs`, `draw.rs`, `layers.rs`, `side.rs`, `card.rs` | A world's window and its five tabs; the map from the region files, drawn in background threads; how it is coloured and what is over it, each with its legend; the lists beside it; a chunk's card |
| `src/world/region.rs`, `chunk.rs`, `nbt.rs`, `cache.rs`, `mods.rs` | Reading a world: region files (and writing them anew for a trim), chunks in every layout the game has used, NBT, the summary of each region kept between openings, the world's mod lists (from `registry_entries.dat` and `level.dat`) |
| `src/world/marks.rs`, `kinds.rs`, `badges.rs`, `structures.rs` | Players' places, the world's spawn and waypoints; structures as kinds, and their badges; what a structure's blueprint put in the world |
| `src/world/find.rs` | The world's search (Ctrl+F): one field for players, structures, biomes, items, traders, mobs and blocks |
| `src/world/fair.rs` | Fair play: the map as the players could have seen it |
| `src/world/portal.rs`, `portal_view.rs`, `put_view.rs`, `view3d/plan_view.rs`, `src/os/ghost.rs` | Nether portals by the game's rules: where each leads and which portal the game takes there; Where to build a portal on the map and in 3D; the mode that sets its places (`put_view.rs`) |
| `src/world/route.rs`, `route_view.rs` | Road through the Nether: two places of the Overworld, the portals the game takes from each, the road's length, direction, height and running time; its part of the planner's card, its line on the map and in 3D |
| `src/world/spawn.rs`, `spawn_view.rs`, `src/os/areas.rs` | Where monsters can appear: the game's rules for the floor, the room for the body and the light; the layer's switch and legend; its squares in 3D |
| `src/world/cut.rs`, `trim/` | Trimming land nobody stayed in: which chunks go by the way chosen, marks by hand with undo and redo, the question, the work region by region with its progress (`trim/trimflow.rs`), the backup |
| `src/world/copies.rs`, `copies_view.rs` | Copies of a world: the zip as the game makes it, checked before it gets its name; which copies on the disk are this world's (the game's and four backup mods'); a world put back from one; the tab and its question |
| `src/world/copies_all.rs`, `copies_all_view.rs` | The copies of all worlds: which files are copies and whose, which may be deleted, deleting them for good; their list on the Disk space screen and its question |
| `src/launcher/fresh.rs` | A new game in a folder of its own, for a pack or a newer version beside the old one: the one order of steps, finishing after a break, and clearing away what was not made |
| `src/launcher/beside.rs`, `src/screens/beside.rs` | A newer game version beside the old one: what is copied from the old game and how it goes in whole; the question, the window when it is done, and the worlds played there when it is taken away |
| `src/world/copies_move.rs` | The worlds copied before the game moves to another version, and put back when that move is undone: their box in the question, the window when a copy failed |
| `src/world/view3d/`, `solid.rs`, `textures.rs`, `model.rs`, `foreign.rs`, `entity.rs`, `room.rs` | A world in 3D: the square's faces, the blocks' models (mods' Bedrock geometry and OBJ too) and pictures, block entities, what one walks on; the view, its panel, flights, portals, what is told of what one points at; Inspect (`study.rs` counts, `study_view.rs` draws); X-ray (`xray_view.rs`) |
| `src/world/tags.rs` | Block tags from the game's and the mods' jars: ore and crops for Inspect, natural ground for X-ray |
| `src/world/blocks.rs`, `blocks_view.rs` | Finding blocks across a whole dimension: their names, reading chunks in the background nearest first, dots on the map and frames in 3D |
| `src/world/hint.rs`, `hint_view.rs` | The question before a hint the game doesn't give: when it is asked, its window |
| `src/world/far.rs`, `lod.rs` | The far land: rings of heights, tiles of blocks |
| `src/world/mob/` | Mobs, players and things in 3D: read from the world, their shapes by the game's own code (`java.rs` runs Java classes), their skins, their faces |
| `src/world/live.rs` | A world being played, as the game or its server saves it |
| `src/world/census.rs`, `things.rs`, `things_view.rs`, `thing_icons.rs`, `naming.rs`, `stack.rs`, `item_icon.rs`, `extra.rs` | Items, mobs and traders of a world (things as they lie in slots, their pictures, mods' extra slots): reading them, finding them, showing them on the map and in 3D, their pictures, their names |
| `src/world/owners.rs`, `owners_view.rs` | Whom a find in a world comes from (`@mod`): mods by namespace, how much each would add; the funnel, its ticks and the chips |
| `src/world/mob/ride.rs`, `src/world/ride_view.rs` | Mounts: speed, jump, health and bag from their attributes, in blocks; their bars on the card and their order in the list |
| `src/world/trade.rs`, `foresee.rs`, `trader_view.rs` | Traders: offers and prices, the offers to come, the trader's window |
| `src/world/advancements/` | The advancements tab: what there is to achieve (`defs.rs`: the files of the game, mods and data packs by the layers of `loot/packs.rs`, load conditions), what each is made of (`parts.rs`), what the players have (`record.rs`), where the nearest biome is (`land.rs`), frames, backgrounds and icons (`pics.rs`), the view itself (`view.rs`, `one_view.rs`, `days_view.rs`, `people_view.rs`) |
| `src/world/recap/`, `view3d/still.rs`, `src/ui/raster.rs` | “World recap”, a picture of a world: the places (`places.rs`), the side and the hour of a view (`angle.rs`), the map as a background (`above.rs`), the numbers (`numbers.rs`), the layout (`card.rs`), background work (`jobs.rs`), the window (`window.rs`) and a view one finds oneself (`own.rs`); one frame of the world in 3D without its window (`still.rs`); drawing egui shapes into a picture (`raster.rs`) |
| `src/world/vault.rs`, `view3d/vault_view.rs` | Who has opened a trial chambers' vault: the world's list, who "you" is, names; the lines in 3D and the counts beside the trial chambers on the map |
| `src/world/loot/`, `view3d/chest_loot.rs` | Loot of containers nobody opened: the game's, mods' and data packs' tables, read as strictly as the game reads them; `java.util.Random` and enchantments — the same code as the offers to come; biomes from the world's seed; what mods change by code; the things laid in slots and what the window and the search say of them |
| `src/share/` | Sharing: `.mrpack` export and import (`pack.rs`), the pack picture (`picture.rs`; Reed–Solomon, frame detection), Wi-Fi (`lan.rs`; UDP discovery, TCP transfer with resume), a world with its mods (`world_pack.rs`), the sharing windows (`view.rs`) and the one choice of files for every way (`packflow.rs`); `pack::program` — what counts as a program a world never brings |
| `src/own_server/` | My server: what a folder is, what runs the server and where its world is, opened in a world's window (`mod.rs`), its mods against the game's and the plans (`pair.rs`), plugins and their checks (`plugins.rs`), the page (`view.rs`); its batches run through `App::run_at` in the server's folder |
| `src/mcp/` | AI apps ([MCP](https://modelcontextprotocol.io) over standard input and output, `--mcp`, no window): the protocol (`mod.rs`), the tools that read (`tools.rs`), what of a text may leave the computer (`clean.rs`), a plan from what is asked, by the same reckoning as the window's (`plan.rs`), carrying it out and taking it back (`deeds.rs`), the request left for the window in `modivi/ai-ask.json` (`ask.rs`), how Claude and ChatGPT are shown Modivi (`connect.rs`); in the window: the request, its question and what was done (`plan_view.rs`), the part of the settings and connecting (`connect_view.rs`). It writes only through `apply.rs`, holding `modivi/open.lock`; while the window is open, the window does it |
| `src/game/last_good.rs` | The mods of the last game that went well, from its log, and how to get back to them |
| `src/screens/home.rs`, `notes.rs`, `lists.rs`, `crashes.rs`, `crashflow.rs` | The first page and its notes ("Just so you know"); the lists of mods, resource packs, shaders and datapacks; the crashes and their timeline |
| `src/screens/dialogs.rs`, `history.rs`, `historyflow.rs`, `versions.rs` | Questions before changes; the history and undo; the window with every version of a file |
| `src/screens/incoming.rs` | What comes in from outside: files dropped onto the window or picked in the system's file window (`os::Picker`, rfd), a pack picture pasted; a `.zip` told by what is in it (`scan::zip_kind`); resource packs and shaders copied in |
| `src/screens/mod_page.rs` | A mod's page: its description and screenshots from Modrinth, what changed in each version |
| `src/screens/catalog.rs`, `installing.rs` | Finding new content: Modrinth's catalog, only what fits this game; its filters; the check before new mods go in and its window: the small one, or the window of the updates (`updating.rs`) with what is new in it |
| `src/screens/upgrade.rs` | Moving to a new game version: which mods are ready, and the move in one batch |
| `src/game/wait.rs`, `src/screens/wait.rs` | Waiting for a newer game version: the mods waited for, the question asked once a day and how it stands; its card, its window and the row on the first page |
| `src/screens/search.rs` | The search window (Ctrl+K): the index of pages, mods and their settings |
| `src/screens/settings/` | The settings screens (a mod, a shader pack, all settings files), the check before saving, the text editor with syntax colouring |
| `src/screens/space.rs`, `server.rs`, `serverflow.rs` | Disk space and the server check, on screen; the server list and what the chosen address reports |
| `src/screens/more.rs` | More: its places in four groups, as cards or a list by the room there is, and where "Back" of each page behind it goes |
| `src/screens/setup.rs`, `setupflow.rs` | Settings, a page on four tabs: the language, the theme, the graphics card, which updates to offer (with a preview), the pre-update check, the waits, Modivi's updates, the game's memory |
| `src/screens/tour.rs` | Window tours, highlights, resume points and inline tips |
| `src/screens/tour_help.rs`, `answers.rs` | Searchable questions and answers, the glossary and the practice exercise |
| `src/screens/support.rs` | Supporting Modivi: a card at the bottom of More (a star on GitHub, the link, help without money); the places to donate in one list (`LINKS`), shown on the card and in a rare note on the main page only once the list has any |
| `src/ui/mod.rs`, `icons.rs`, `app_icon.rs` | Theme, text size and widgets, vector icons, the app icon (`build.rs` embeds it in the exe, with the version shown in its Properties) |
| `src/ui/motion.rs` | The playful animations, with their own switch; like every animation, they stop when the system asks for reduced motion |
| `src/ui/wait.rs` | The question whose button opens after a few seconds, and the kinds of deletion and hints whose wait can be switched off |
| `src/ui/emoji.rs` | Emoji and other characters of mod, world and server names, from the system's fonts |
| `src/ui/images.rs` | Lazy image loading, downscaling, the icon atlas and cache |
| `src/ui/markdown.rs` | Modrinth descriptions and release notes: Markdown and HTML rendered with egui |
| `src/ui/outline.rs` | Modrinth's category icons: the subset of SVG they use, drawn as egui lines |
| `src/ui/find_box.rs` | The search box over a list, with the words found lit up |
| `src/ui/suggest.rs` | The mods offered under a search field after `@` (the world's search and Ctrl+K), and the field's filters lit |
| `src/ui/term.rs` | Words underlined with dots and explained on hover and from the keyboard (`[word](term-…)` in a text, explanations in `term.ftl`) |
| `src/access/` | Accessibility: what the system has on (read in `os/mod.rs`) and what is picked (`mod.rs`), the section and the one-time welcome (`view.rs`) |
| `src/matching.rs` | How typed words find things (Ctrl+K, the lists, the settings, a world): every word in any order, whole, as a word's start, inside a word or with a slip, across keyboard layouts |
| `src/i18n.rs`, `i18n/` | Fluent translations, language choice, system fonts for CJK |
| `src/sha256.rs` | SHA-256 without a library: a new Modivi (`net/update.rs`), the packed Direct3D libraries |
| `src/time.rs` | Dates and times in UTC without a date library: now, file times, calendar arithmetic |
| `src/fault.rs` | A failure of the disk or of a file on this computer in words (no space, held by another program, no access, missing, a broken pack), from the system's error kind or code |
| `src/os/` | Everything asked of the operating system (`mod.rs`, `mac.rs`) and of the graphics card in 3D (`scene.rs`, `fancy.rs`); the only place with `unsafe`, each block with a `// SAFETY:` comment. `os::scan` and `os::antivirus`: a file checked by the system's antivirus (Attachment Manager), and whether one is active. Windows only: `graphics.rs` — the graphics cards, their drivers and what OpenGL answers; `dialog.rs` — a system message with buttons of its own; `direct3d.rs` — the window through Direct3D when OpenGL does not start: ANGLE from `vendor/angle/` unpacked, checked and loaded |
| `src/testkit.rs` | What the tests of several modules share: temporary folders, zips, mods as the scan makes them (tests only) |
| `tools/shot.ps1` | Window screenshot and memory measurement, for UI checks |
