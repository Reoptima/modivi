<h1 align="center">
<a href="https://www.youtube.com/watch?v=m1NgAE_-I2c">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/cover-en.webp">
  <img src="docs/readme/cover-en.gif" width="1080" alt="Modivi, a mod and world manager for Minecraft: Java Edition. A village in 3D, the map, installed mods, a zoom setting and a modpack picture.">
</picture>
</a>
</h1>

<p align="center">
  <a href="https://github.com/Reoptima/modivi/releases/latest">Download</a> &nbsp; · &nbsp; <a href="https://modivi.me">Website</a> &nbsp; · &nbsp; <a href="https://www.youtube.com/watch?v=m1NgAE_-I2c">▶ Trailer (2:02)</a> &nbsp; · &nbsp; <a href="#installation">Installation</a> &nbsp; · &nbsp; <a href="#reference">Reference</a> &nbsp; · &nbsp; <a href="#support-modivi">Support</a> &nbsp; · &nbsp; <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="news/0.1.2/en.md"><img src="docs/readme/version.svg" alt="Version 0.1.2"></a>
  <a href="LICENSE"><img src="docs/readme/license.svg" alt="GPL-3.0-or-later"></a>
  <a href="https://github.com/Reoptima/modivi/actions/workflows/build.yml"><img src="https://github.com/Reoptima/modivi/actions/workflows/build.yml/badge.svg" alt="Build status"></a>
</p>

**Modivi is a mod and world manager for Minecraft: Java Edition.** It updates mods and finds what stops the game from starting. It opens saved worlds in 3D, backs them up and makes them smaller. It works with your existing launcher and game folders. No Modivi account required.

**Mod loaders** &nbsp; Fabric · Quilt · NeoForge · Forge &nbsp; · &nbsp; [Supported launchers](#installation)

## Update multiple mods at once

Choose which updates to install. Modivi checks the selected versions for known conflicts. Disabled mods and pinned versions stay as they are.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/update.webp">
  <img src="docs/readme/update.gif" width="900" alt="The home page says 8 mods can be updated. A window lists the new versions and the one held back by a conflict with Iris. After the update, an Undo button appears.">
</picture>

[Updates, pinned versions and downgrades](docs/en/my-mods.md) · [Restoring files](docs/en/history.md)

## Catch conflicts before launch

In this example, Waystones needs the Balm library, and Zoomify targets a different Minecraft version. Modivi offers to download the library and replace the incompatible file. You can review both changes before applying them.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/fix.webp">
  <img src="docs/readme/fix.gif" width="900" alt="The check finds duplicate Sodium files, missing Balm and an incompatible Zoomify version. The card turns green after the fixes.">
</picture>

If there is no compatible version, Modivi may offer to disable the mod. [What Modivi checks](docs/en/check.md)

## Explore a saved world in 3D

Pick a spot on the map and open it in 3D. Lower the height slice to see inside a building, then open a chest to check its contents. Minecraft can stay closed.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/inside.webp">
  <img src="docs/readme/inside-motion.webp" width="900" alt="A height slice reveals a room under the roof. The chest contains apples, bread, potatoes and emeralds.">
</picture>

[▶ Watch the 28-second 3D tour](https://modivi.me/docs/readme/world.mp4) · [Map, fair play and 3D](docs/en/worlds.md)

<details>
<summary><strong>See a Nether portal preview and villager trades</strong></summary>

Place a portal preview to see where to build the other end in the Nether. The preview leaves the save untouched.

![Portal preview and destination coordinates in Modivi](docs/readme/portal.webp)

Inspect a villager to see their profession and trades. This fisherman buys string for emeralds.

![Fisherman window with offers and trade levels](docs/readme/trade.webp)

</details>

## See your advancements and sum up a world

A world’s **Advancements** tab shows what every player has earned in the game and its mods, and what is left. If an advancement needs several mobs, biomes or items, each one is listed, and a biome on explored land opens on the map.

<img src="docs/screenshots/en-advancements.webp" width="900" alt="The Advancements tab of the example world Journey: what is almost done, and the monsters still missing for Monsters Hunted.">

**World recap** makes one picture out of a view of the world, its numbers and the advancements you choose. Modivi finds the view, or you pick your own in 3D. Copy the picture into a chat or save it to Downloads.

<img src="docs/screenshots/en-recap.webp" width="900" alt="World recap of the example world: the finished picture, its numbers with ticks, and the backgrounds to choose from.">

The world of a server kept in a folder on your computer opens the same way, for viewing only. [Advancements and recap](docs/en/worlds.md#a-worlds-window-map-advancements-trimming-and-copies) · [The world of your own server](docs/en/together.md#my-server-beta)

## Trim a world and preview the savings

The map shows where players spent time. Red marks the chunks selected for removal. In this example, the terrain could shrink from **349 MB to 190 MB** or down to about **17 MB**, depending on the settings.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/map-en.webp">
  <img src="docs/readme/map-en.gif" width="900" alt="The selected area and estimated terrain size change between Normal and Very strong.">
</picture>

**Check the red area for builds you want to keep.** Minecraft regenerates removed chunks when you revisit them. The original files stay in a backup that also uses disk space.

[Trim settings](docs/en/worlds.md) · [Restore a backup](docs/en/history.md)

Modivi can also copy a whole world into the same kind of zip that the game’s Make Backup button creates, and put the world back from one. The present world goes to the backup first. [Copies of a world](docs/en/worlds.md#a-worlds-window-map-advancements-trimming-and-copies)

<details>
<summary><strong>See a world restored from history</strong></summary>

This demo uses a test save. It shows the trim entry in history, the confirmation dialog and the restored map.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/restore.webp">
  <img src="docs/readme/restore.gif" width="900" alt="The trim is selected in history and undone. The restored map is shown next.">
</picture>

</details>

## Edit mod settings inside Modivi

Press **Ctrl+K** to find a setting by name. For supported formats, Modivi shows the current value and lets you edit it directly. Compare the old and new values before saving.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/settings.webp">
  <img src="docs/readme/settings.gif" width="900" alt="Search finds a Zoomify setting. Scroll zoom is switched off, reviewed and saved to history.">
</picture>

[Mod and shader settings](docs/en/game-and-mods.md) · [How search works](docs/en/search.md)

## Share a modpack with a friend

Share a **picture** in chat that encodes the Modrinth versions in your pack. Your friend can paste it into Modivi to see what they need. On the same **Wi-Fi** network, transfer the files directly. To include a **world**, bundle it with its mods in a single `.mrpack` file.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/share.webp">
  <img src="docs/readme/share.gif" width="900" alt="A modpack picture, a .mrpack export and the file list shown before a Wi-Fi transfer.">
</picture>

Prism Launcher and the Modrinth App also support `.mrpack`. [Sharing and server checks](docs/en/together.md)

## When the game crashes

Modivi shows which mods were running when the error occurred and what changed since the last successful launch. A mod in the report is a clue. You can temporarily disable it to test the idea.

![A crash involving the example mod Map Corner, with a suggested test and a similar GitHub issue.](docs/screenshots/en-crash.webp)

[Reading crash reports](docs/en/crashes.md)

<details>
<summary><strong>Starting without any mods</strong></summary>

In Pick mods, choose what you want to change about the game. Modivi suggests a set of compatible mods. For the official launcher, it can also install Fabric or Quilt as a separate installation.

![Preferences and suggested mods](docs/screenshots/en-pick-mods.webp)

In the catalog, you can choose an individual mod and check its dependencies before installing it.

![Mods for the current game version and mod loader, with example mods](docs/screenshots/en-catalog.webp)

[Pick mods](docs/en/pick-mods.md) · [Modrinth catalog](docs/en/find.md)

</details>

## Installation

Download **Modivi-Setup.exe** from the [latest release](https://github.com/Reoptima/modivi/releases/latest) and run it on **64-bit Windows 10 or 11**. It installs Modivi for your user only, without administrator rights, and puts it in the Start menu. The same release has Modivi.exe, a single file that runs without installation. Neither file is signed yet, so Windows may ask you to confirm the first start: [what to press](docs/en/install.md#windows-10-and-11-64-bit). Check which installation is selected before changing mods.

On Windows, Modivi works with Minecraft Launcher, Prism Launcher, the Modrinth App, CurseForge App and ATLauncher. Builds for **Linux** (x86-64) and **macOS** (Apple silicon) are in the same release and are experimental. [Other platforms, checking the file and command line](docs/en/install.md)

## Support Modivi

If Modivi has helped you, [star the project on GitHub](https://github.com/Reoptima/modivi) or share it with a friend. You can also [report a bug](https://github.com/Reoptima/modivi/issues) or help with [translations](CONTRIBUTING.md).

Modivi is free and open source. You can support development on Ko-fi or Patreon.

<a href="https://ko-fi.com/reoptima"><img src="docs/readme/ko-fi.png" width="218" alt="Support Modivi on Ko-fi"></a> &nbsp; <a href="https://www.patreon.com/c/Reoptima"><img src="docs/readme/patreon.svg" width="120" alt="Support Modivi on Patreon"></a>

[Suggest an idea](https://github.com/Reoptima/modivi/issues/new?template=idea.yml) · [How reminders work](docs/en/modivi.md)

## Reference

**Want step-by-step help?** Select <kbd>?</kbd> in Modivi. The built-in help answers 24 common questions and can take you straight to the relevant screen. You can also practice an update and undo on a sample mod without changing game files.

| Topic | Read more |
| --- | --- |
| Launch | [Pre-launch checks](docs/en/check.md) · [Crashes](docs/en/crashes.md) |
| Adding mods | [Pick mods](docs/en/pick-mods.md) · [Catalog and dependencies](docs/en/find.md) · [Updates and versions](docs/en/my-mods.md) |
| Game | [Settings, shaders and keys](docs/en/game-and-mods.md) · [Ctrl+K search](docs/en/search.md) |
| Worlds and servers | [Map, 3D and trim](docs/en/worlds.md) · [Modpacks, Wi-Fi and servers](docs/en/together.md) |
| Files | [Backups and restore](docs/en/history.md) · [Memory measurements](docs/en/performance.md) |
| Modivi | [History, tour and app updates](docs/en/modivi.md) · [Accessibility](docs/en/accessibility.md) · [Installation and CLI](docs/en/install.md) |

## Technical details

Modivi is a native Rust application built with egui and OpenGL. The home screen used **68–70 MB** of private memory in a Windows 11 test. [Test setup and results by screen](docs/en/performance.md)

<details>
<summary><strong>Backup location and recovery limits</strong></summary>

Before replacing or removing files, Modivi backs them up under `modivi/backup/` in the game folder. Choose a change in **What Modivi changed** and review the files. Restore stops if the backup is incomplete. Deleting a backup removes the option to restore those files from history. Restoring files does not recreate a deleted Modrinth App installation record.

[Journal, queue and recovery after an interruption](docs/en/history.md)

</details>

<details>
<summary><strong>Privacy and network requests</strong></summary>

Modivi has no ads or telemetry. It does not require a Modivi account.

| Service | When Modivi connects | What it sends |
| --- | --- | --- |
| [Modrinth](https://modrinth.com) | File identification, updates, catalog searches, descriptions, images and mod suggestions. At most once a day while you wait for mods to support a newer Minecraft version | SHA-1 hashes of files, search queries and, with **Hide installed**, the IDs of installed Modrinth projects |
| [Fabric](https://meta.fabricmc.net), [Quilt](https://meta.quiltmc.org), [NeoForge](https://maven.neoforged.net) and [Forge](https://files.minecraftforge.net) | Checking for loader updates or installing Fabric or Quilt. At most once a day while you wait for a newer Minecraft version | Requests for version lists and installation metadata |
| Fabric, even with a different loader | Listing Minecraft versions when switching versions, and at most once a day while you wait for a newer one. For versions before 1.14 or if Fabric is unavailable, Modivi uses Modrinth | A version list request |
| GitHub issue search | Checking for similar crash reports | Error keywords and a method name, without local paths or usernames |
| [GitHub Releases](https://github.com/Reoptima/modivi/releases) | An optional update check at most once a day. Downloads from GitHub and release-assets.githubusercontent.com start when you choose **Update** | A request for the latest release, or for the list of releases if you chose betas, with the user agent `modivi/<version>` |
| GitHub's bug report form | When you select **Report a bug**: it opens in your browser | The versions of Modivi, the system, the game and its loader, and the launcher's name, in the page's address |
| Servers in `servers.dat` or an address you enter | While **Check a server** is open | A status request with the server address and game protocol number. If no port is specified, a DNS SRV lookup may be needed |
| Your local server (`127.0.0.1` or its `server-ip`) | Opening **My server**, checking again or preparing a change | A status request to the configured server |

Images in release notes and mod descriptions load from the linked sites while the relevant page is open. Windows antivirus scans run locally. Your antivirus settings control what the scanner sends to its provider.

**AI apps (beta)** are off until you turn them on in **Settings → AI apps**. An app you connect, such as Claude or ChatGPT, then gets Modivi's answers about the game, and its maker's servers process them under that app's rules. The answers leave out user and player names, paths outside the game folder, server addresses, chat and settings that look like passwords.

**Wi-Fi sharing** uses the local network. The exchange includes a four-digit code, game and loader versions, file counts, icon URLs, file names, versions and hashes. The recipient requests the missing files. When online, Modivi can also check hashes against Modrinth. Windows may ask for network access the first time you share.

[AI apps](docs/en/ai-apps.md) · [What the other player receives](docs/en/together.md) · [File checks](docs/en/history.md)

</details>

<details>
<summary><strong>File sources and integrity checks</strong></summary>

Modivi downloads mods from `cdn.modrinth.com` and checks their SHA-1 hashes. Compatibility checks may read part or all of a JAR before installation. If Modrinth is unavailable, Modivi can get Fabric API from `maven.fabricmc.net` and check it against the accompanying `.sha1` file. Modivi updates come from GitHub Releases and are checked against SHA-256 checksums.

[Checking updates and local files](docs/en/my-mods.md) · [Application updates](docs/en/modivi.md)

</details>

<details>
<summary><strong>Languages and accessibility</strong></summary>

The interface is available in 12 languages including English, Russian, Spanish, Brazilian Portuguese, German, French, Polish, Turkish, Ukrainian, Japanese, Korean and Simplified Chinese. Modivi checks the game language first, then the system language, then falls back to English. Select the globe to switch. Keyboard navigation, screen readers, high contrast, text up to 200% and reduced motion are supported.

![Modivi with high contrast and larger text](docs/screenshots/en-access.webp)

[Accessibility settings](docs/en/accessibility.md)

</details>

<details>
<summary><strong>Build from source and architecture</strong></summary>

Use stable Rust. Windows builds also need MSVC and the Windows SDK.

```sh
cargo build --release
cargo test --release
```

[Architecture, builds and code map](ARCHITECTURE.md) · [Contributing and translations](CONTRIBUTING.md) · [Libraries and fonts](THIRD-PARTY-NOTICES.md)

</details>

---

The name comes from the Latin *modus vivendi*, "a way of living together".

Modivi by [Reoptima](https://github.com/Reoptima) · [GPL-3.0-or-later](LICENSE) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

World shown in the 3D demo — [ikalyxa](https://mcmeddon.com/worlds/20240620-ikalyxa) by McMeddon · [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) · [Creator’s terms](https://mcmeddon.com/terms).

Music in both videos — [Digital Lemonade](https://incompetech.com/music/royalty-free/index.html?Search=Search&isrc=USUAN1700010) by Kevin MacLeod (incompetech.com), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Edited for length and volume, with fades.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

Modrinth, Fabric, Quilt, NeoForge, Forge, Prism Launcher, CurseForge and ATLauncher are independent projects. Modivi uses their public services and files.
