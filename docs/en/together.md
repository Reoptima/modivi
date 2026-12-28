[Русский](../ru/together.md) · [Back to README](../../README.md)

# Playing together

The tools under **More → Multiplayer**:
- **Share a modpack.** The modpack as a `.mrpack` file, as a picture to paste into a chat, or over Wi-Fi to someone
  nearby; a world together with the mods it needs; someone else's pack taken in the same ways. Mods from someone
  else's pack that Modrinth doesn't know arrive unticked, and on Windows the antivirus checks them before they are
  installed.
  - A pack from a file or a picture can go in **as a separate installation** of the official launcher: a new game
    folder (`.minecraft/games/<name>` by default), its entry in `launcher_profiles.json` with that `gameDir`, Fabric or
    Quilt of the pack's version when the launcher lacks it, the pack's files and its settings (`config/`,
    `options.txt`), and optionally your own options and server list. Modivi picks this way itself when the pack is
    for another game version or loader, or when your game already has mods of its own. One task, undoable; removing
    the installation later moves its whole folder into Modivi's backups and takes its entry out of the launcher.
    Not yet over Wi-Fi.
  - The same separate installation can be made **in Prism Launcher or the Modrinth App**, as each makes a new one, and
    Modivi downloads the pack's files itself. Prism: `instance.cfg` and `mmc-pack.json` in a new instance folder (Prism
    fetches the game and the loader at the first start). Modrinth App: the five rows its own `create_instance` writes
    into its `app.db`, in one transaction, only with the app closed and only for the database version Modivi was
    checked against (Modrinth App 0.23.3). The instance is written as installed, ready to play at once, so only for
    a game the Modrinth App has already installed (the game with its loader in `meta/versions` and the Java it asks
    for); otherwise, and with another database version, the pack is handed to the Modrinth App, which installs the
    game and makes the instance itself. Undo takes the new instance out of the launcher's list again. Prism only in
    tests.
  - **If the installation is interrupted** (Modivi closed, the computer switched off, no space left), either the new
    game is already in the launcher and its My game page offers to install the rest, or there is no new game and
    no folder of it is left. The Minecraft Launcher and the Modrinth App must be closed when the entry is written.
- **Check a server.** Whether the servers in the game's list, or an address you type, will let you in, and the mods a
  Forge server asks for.
- **My server** (beta: the section is new and still changing). A server in a folder on this computer: its own problems,
  its mods against the client pack (the mods of your game) with **Sync to server** and **Get from server**, plugins,
  settings and undo, its world on the map and its players' advancements.

![Share a modpack: one choice of files for a pack picture, a pack file or Wi-Fi, what goes in the picture, and the other ways](../screenshots/en-share.webp)

## Sharing a modpack

![A pack picture: 15 mods encoded in an image to paste into a chat](../screenshots/en-picture.webp)

- **One choice of files** for a picture, a file and Wi-Fi. Before anything is sent, Modivi counts what goes by the
  chosen way, with the libraries it needs; a picture leaves out what it cannot carry.
- **`.mrpack` file** (the Modrinth format, also opens in Prism Launcher and the Modrinth App):
  - you can share everything or pick files with checkboxes;
  - what the picked mods need is added automatically;
  - files that are not on Modrinth are embedded in the file.
- **Pack picture:**
  - the pack is encoded into an image you can paste into a chat. It holds Modrinth version IDs, 7 bytes per file,
    with Reed–Solomon error correction;
  - it still decodes after a messenger recompresses it to JPEG or scales it down;
  - it fits about 380 files. The recipient copies it and presses "Paste picture" or Ctrl+V in Modivi, or picks or
    drops the image file.
- **Over Wi-Fi to someone nearby**, with no server and no internet:
  - the receiving Modivi discovers shared packs on the local network over UDP and matches them by a four-digit code;
  - it takes the file list first, then only the files it lacks, over TCP. Each file is checked by SHA-1 against the
    sender's list and, with internet, against Modrinth; files Modrinth does not know are shown as a separate group;
  - progress goes through four steps: list, files, installing, final check;
  - after a break or pause Modivi looks for the same pack even if its address changed. It rechecks cached files
    and resumes from the saved position when the data matches. If the pack changed, cancel the transfer and
    select the new share. Matching four digits alone do not resume a transfer;
  - the share stops after 15 idle minutes. So far it has been tested between two copies of Modivi on one computer.
- **A world with its mods.** "Share a modpack" → "A world with its mods" → pick a world. Modivi writes one `.mrpack` to
  "Downloads":
  - the world's files under `overrides/saves/<world>/`, without its `session.lock`;
  - the mods the world was played with (read from the world, see Worlds), plus the mods those depend on, and
    optionally all your other switched-on mods. A world that keeps no list of its mods gets all switched-on mods, and
    the window says so;
  - large worlds are written in the background with progress and a Stop button, as a `.part` file renamed only when
    complete. A world open in the game is refused (on Windows its `session.lock` is seen as locked; tested with a
    lock taken the same way, not yet with a running game). On Linux and macOS that lock only advises and cannot be
    seen, so there a world is refused while the game runs in its folder at all;
  - on the other side the file is picked ("Choose world file…") or dropped onto the window like any pack, and the
    world is one more ticked line. It
    goes into `saves` under its own name, or "Name (2)" if that name is taken: an existing world is never replaced.
    It is unpacked into `.minecraft/modivi/unpacking/` first, every path is checked, and world and mods are one batch
    in the history of changes;
  - only as a file for now: the Wi-Fi transfer moves single files by SHA-1, and a world is hundreds of them.
- **Installing someone's pack.** Modivi compares the pack with your files and shows a list with checkboxes:
  - missing files are downloaded;
  - newer versions are offered as updates;
  - where yours is newer, yours is kept;
  - identical files are skipped;
  - a mod you got from elsewhere (CurseForge, say) is recognised by its mod ID and not installed twice.

  Your files that are not in the pack stay where they are.
- **Server mods:** a separate folder with only what a server needs, and a note on which loader to install there.
- **Files from other people.** A mod is a program, and Modivi can't vouch for a file that didn't come from Modrinth.
  - When a pack arrives as an `.mrpack` file or over Wi-Fi, every file, including those packed inside the `.mrpack`,
    is checked against Modrinth by its SHA-1. Mods Modrinth doesn't know arrive unticked, in a group of their own.
    You can tick them; before they are installed, a single question for the whole batch explains the risk, and its
    button becomes active after 3 seconds.
  - Without an internet connection such mods stay unticked; over Wi-Fi, only files the sender's Modivi had matched on
    Modrinth are pre-ticked.
  - On Windows, each mod that isn't from Modrinth (including a `.jar` dropped onto the window) is scanned by the
    system's antivirus before it reaches `mods`. This uses the Attachment Manager call that browsers and mail clients
    use (`IAttachmentExecute::Save`), so it works with any antivirus registered with Windows Security. If a threat is
    found, the mod is not installed; if no antivirus is active, Modivi says the files can't be checked. Linux and
    macOS have no such check.
  - Worlds shared with their mods never bring programs: `.exe`, `.bat`, `.ps1`, `.jar`, `.dll`, `.lnk`, `.sh`, `.app`
    and similar files are skipped.
  - When you share your pack, mods Modrinth doesn't know are marked: the recipient gets them unticked and decides.

<p>
  <img src="../screenshots/en-server.webp" alt="Check a server: three servers from the game's list with their verdicts, and the details of the one chosen" width="49%">
  <img src="../screenshots/en-own-server.webp" alt="My server: a server folder, the client pack held against it, and a note about a client-side mod the server does not load" width="49%">
</p>

## Will a server let you in

- **Which servers.** The ones you added in the game under Multiplayer: Modivi reads the game's `servers.dat` (servers
  the game keeps hidden are left out). Any other server can be checked by typing its address.
- **How they are asked.** The way the game's own server list asks them, the Server List Ping: a handshake and a
  status request over TCP, then a ping for the response time. The handshake carries your game's network protocol
  number, read from the game's own `version.json`, so a proxy serving several versions answers for yours. All servers
  are asked at once in the background, with a 5-second limit per step, and only while the window is open.
- **One address or the whole list** can be asked again. Free slots are shown when the server reports them; a game
  version that fits is no promise of getting in when the server's mod list is missing or incomplete.
- **What you see** for each server: whether it answers, its game version against yours, players online, its message
  of the day, the response time, and one verdict: will let you in, version fits, might not let you in, won't let you
  in, not answering.
- **Forge mods.** Forge servers list their mods in the answer (`forgeData`, including the packed `d` string of
  1.18.2+, or `modinfo` for 1.7–1.12). Modivi compares that list with your switched-on mods the way Forge's server
  list does: by mod ID, and versions character by character.
  - **Get what's missing** switches on a copy you already have, and finds the rest on Modrinth in the server's exact
    version. Where Modrinth has only another version for your game, it is offered unticked.
  - A mod in another version has a button that opens that mod's version list.
- **Servers that do not say.** Vanilla, Paper, Fabric and Quilt servers do not list their mods, and NeoForge servers
  for 1.20.2 and newer only say that they are modded. Modivi says so and checks only the game version.
- **SRV records.** An address without a port can point elsewhere through a DNS SRV record (`_minecraft._tcp.<name>`),
  as many hosts rely on. Modivi queries it without another library: on Windows through the system resolver
  (`DnsQuery_W`), elsewhere with one UDP query to the name servers in `/etc/resolv.conf`.
- **Refused last time.** When the game's own log tells that a server from the list did not let you in for mods you
  lack, its card says so in one quiet line, with **Install**. The log is read only while the window is open:
  `logs/latest.log` and the three logs before it. A try is the lines after `Connecting to <host>, <port>` (the address
  as written, matched with the card's); the mods are the ids in the fixed log lines of Fabric API's registry sync
  (`Registry entry (<id>:…) is missing from local registry`, `Received unknown remote registry (<id>:…)`) and of
  NeoForge's channels (`Channel [<id>:…] failed to connect`), not the reason shown on screen, which is in the game's
  language. Ids your switched-on mods already provide are left out; **Install** looks the rest up on Modrinth as Get
  what's missing does, in the newest version for your game (the log does not name the server's). Nowhere else is it
  shown.
- **Not checked:** whitelists, bans and plugin checks. The status answer does not reveal them.

## My server (beta)

Beta: the section is new and still changing.

A small server in a folder on this computer (or in a shared folder at home), where its owner gets it ready before
moving it to a hosting or a VPS by hand. One page under More → Multiplayer, also found with Ctrl+K. There is no remote
access: Modivi works only in the folder you pick, never starts or stops the server, and never changes its loader or
its jar.
- **Picking the folder** through the system's folder window. The folders you add are kept in Modivi's settings
  (`own_servers`); taking one off the list leaves its files alone.
- **A server, not a game.** A server folder has `server.properties` (written at the first start) or what a server
  installer leaves: `fabric-server-launch.jar` or Fabric's one-file launcher
  `fabric-server-mc.<game>-loader.<loader>-launcher.<v>.jar`, `quilt-server-launch.jar`, Forge's and NeoForge's
  `libraries/net/minecraftforge/forge/` and `libraries/net/neoforged/neoforge/` (`.../neoforged/forge/` for 1.20.1),
  the jars of Paper, Purpur and Spigot. A game's folder (`options.txt`, `launcher_profiles.json`,
  `versions/<id>/<id>.json`) is told apart; a folder that is both asks which one is meant.
- **Engine and game version** from the installer's library folders: Fabric's `fabric-loader` and `intermediary`,
  Quilt's `quilt-loader`, Forge's `<game>-<forge>`, NeoForge's version mapped to the game's (three numbers: `21.1.77`
  is 1.21.1; four numbers: `26.1.0.5` is 26.1, after NeoForged's versioning documentation). Otherwise from
  `version.json` inside a server jar, the jar's name (`paper-1.21.4-232.jar`) or `versions/<game>/`.
- **EULA.** Without `eula.txt`, or with `eula=false`, the server stops at once; Modivi says so, links to the EULA and
  can open `eula.txt` for you to change. It never writes `eula=true` itself.
- **Running or Offline:** the status request on `127.0.0.1:<server-port>` (or `server-ip`), and on Windows whether its
  jar or its mods are held open by Java. While it runs, its files are not changed: you can look and compare.
- **The server's own problems,** each with its button: the same checks as for the game, from the server's side. A
  client-side mod (Modrinth's `server_side: unsupported`, or the mod says so itself) is a problem there, "may keep the
  server from starting", with **Remove**; a server-side mod is fine. The same rule decides what Share → Server mods
  leaves out (`model::client_only`). Where the server's loader leaves such a mod out by itself (see the next
  paragraph), it is not a problem but a note under the rest, **Just so you know**, with the same button. As for the game, one
  cause is one card.

  Dependencies and incompatibilities a mod declares for the client alone do not count on a server, and those for a
  server alone do. A mod the server's loader does not load (`"environment": "client"` in Fabric and Quilt,
  `clientSideOnly` in Forge 47.3.25+ for 1.20.1 and 49.0.6+) does not count as an installed dependency of others.
  NeoForge and older Forge load such a mod.
- **Against the client pack** (the mods of your game): one verdict (players with the client pack can join, may not be
  let in, can't join, another game version or mod loader) and the mods in four groups: **Client and server** (the
  same, other versions, missing on either side), **Server-side mods**, **Client-side mods**, **Side not specified**
  (Modrinth does not know the mod and the mod does not say). Mods are matched by their mod ID, else by their Modrinth
  project.
  - **Sync to server:** a plan with ticks. Your file goes in where the server needs it, your version replaces
    another one, client-side mods leave; mods only the server has that the client would need too leave only when
    ticked; server-side mods stay. Files are copied from your game's `mods/` (a copy beside it first, then into
    place), so nothing is downloaded.
  - **Get from server:** the server's mods your game lacks, and its newer versions, copied into your game.
  - A different game version or loader blocks both plans and says where the loader is changed.
  - **Share client modpack** goes to Share: a file, a picture or Wi-Fi, as for any pack.
- **Open the world** shows the server's world in [a world's window](worlds.md#a-worlds-window-map-advancements-trimming-and-copies):
  the map and 3D, the players' advancements and World recap. The world is only read: there are no tabs for trimming,
  copies and disk space. The button appears once the server has made its world.
  - The world is the `level-name` folder from `server.properties`. The Nether and the End are also found where Paper
    before 26.1 and Spigot keep them: in the folders `<world>_nether` and `<world>_the_end` beside it. If a dimension is
    in two places, the one with the newer region files is shown. Worlds moved by start options (`--universe`,
    `--world-container`) are not looked for.
  - Players' names come from the server's `usercache.json`, `whitelist.json` and `ops.json`, and on Paper and Spigot from
    the player's own file too. A server's world has no host: whoever was there last comes first. The advancements of the
    chosen player are read at once, the other players are counted in the background, 24 at a time.
  - The list of advancements follows the server's mods and the world's data packs. Titles, pictures and block colours
    come from your own game of the same version. Without such a game the list is read from the server's unpacked jar
    (`versions/<game>/`), and the titles and pictures from the game shown in Modivi; what it lacks is named in English.
  - While the server is running, the world's files are read in one low-priority thread and are not held open. The map,
    3D and the advancements update when the server saves the world.
  - What the map read is kept outside the world, in `<server>/modivi/maps/`, so that it is not read anew.

![The world of a server from a folder on this computer: its four players in 3D, for viewing only (names are made up)](../screenshots/en-server-world.webp)

- **Plugins** on a Paper, Spigot or Purpur server (one server; no proxies, no Folia):
  - read from `plugins/*.jar`: `paper-plugin.yml` wins over `plugin.yml`, as Paper reads them (`name`, `version`,
    `api-version` as written, `depend`/`softdepend` in both YAML list forms, `dependencies.server` with `required`);
  - problems with their buttons: a file that is no plugin or is a mod, two copies of one plugin, a missing `depend`, an
    `api-version` newer than the server's game version, a Paper plugin on Spigot; a plugin dropped among a mod
    server's mods is named as such;
  - switched off by `.disabled` after the name: Paper and Spigot load only `*.jar` right in `plugins/` (checked in
    their sources: Paper's `FileProviderSource`, Bukkit's `JavaPluginLoader`);
  - identified and updated through Modrinth by SHA-1, asking only for the server's own platform (`purpur`, `paper`,
    `spigot`, `bukkit`): Modrinth answers with a version for any loader asked, so a proxy's is never asked. No Hangar,
    no Spiget;
  - ticked several at once, as in the lists of mods: switched on or off, updated or removed together.
- **Server settings** (the server's, its plugins' and its mods') open in the same settings view as the game's mods': `server.properties`,
  `bukkit.yml`, `spigot.yml`, `config/paper-global.yml`, `config/paper-world-defaults.yml`, `purpur.yml`, and the
  files in `plugins/<name>/`. Saving is a batch in the server's folder, undone from its history.
- **Backups and undo** in the server's own folder: `<server>/modivi/backup/<time>/` with its `journal.json`, and the
  server's own What Modivi changed undoes a batch. The same batches as everywhere: the question first, several files
  at once, the message with **Undo**.
