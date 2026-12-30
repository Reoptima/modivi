[Русский](../ru/ai-apps.md) · [Back to README](../../README.md)

# AI apps (beta)

Modivi has no AI of its own. It can let an AI app on the same computer (Claude, ChatGPT with Codex, LM Studio or any
other that connects programs over [MCP](https://modelcontextprotocol.io)) read the state of the game and, with a
separate permission, change it. All of it is off until the player turns it on in **Settings → AI apps**.

## What it may do

| Tick | What the app gets |
|---|---|
| **Let AI apps ask Modivi** | The game's version and loader, the mods, the problems Modivi found, crashes, settings, the names of the worlds, and Modrinth's catalog for this version |
| **They may change the game** | Installing, updating and switching mods on and off, resource packs and shaders, updating the loader, and changing settings of the game and of mods |
| **Do it at once, without the “Apply” button** | The same, without a question for each change |

Turning off a tick turns off the ones under it. The app is told at its next question that access is off.

The ticks cover what an app does through Modivi. An app with its own access to the computer's files (one that runs
commands, for example) can also change the game directly. Modivi cannot prevent that, does not list such a change in
**What Modivi changed** and cannot undo it. While changes are not allowed, Modivi tells the app where the player can allow
them, and asks it to say so before it edits the files another way. An open Modivi window shows such changes once the
player comes back to it.

It cannot delete anything for good, trim worlds or put them back from copies, install files that are not from Modrinth,
change Java's arguments or the game's memory, or change Modivi's settings and its own permissions. A path to a file is
not accepted from it in any form.

## How a change is made

The app sends what it wants, not files or steps. Modivi works out the plan: what comes along, which versions go
together, what does not fit and why. The window shows the whole plan before anything is changed, with the app's own
words apart, as Modivi does not check them. **Apply** carries it out as one change, **Decline** drops it, and the app
learns which it was. If the game's files changed while the question was open, the plan is worked out anew and shown
again.

- If a mod to be switched off has blocks or items in worlds, the plan names these worlds and Modivi copies them first.
  If a copy fails or there is no room for it, the mod stays.
- While the game is open, the change waits until it is closed.
- Each change is marked “Made by the AI app” in **What Modivi changed** and is undone there like any other ([Backups
  and undo](history.md)).

Where the app decides by itself, the home page shows what it did, with **Put it back as it was**. Some changes wait for
the player even then: a mod that is new and has few downloads, a mod file that could not be read, worlds that could not
be copied, and an undo that would take things out of worlds.

## Connecting

**Connect…** opens a window with a button for Claude and one for ChatGPT. Modivi writes a description of itself to
`.minecraft/modivi/connect/` and asks the app to show it; the player presses **Install** in Claude or **Connect** in
ChatGPT. Claude shows a red warning there, as it does for every extension that comes from a file. For other apps,
**Copy the setting** gives the `mcpServers` text. Modivi does not change the settings of these apps itself.

The app starts Modivi without a window (`--mcp`) from the place where its file lies. A Modivi in Downloads or a
temporary folder therefore offers to move first, and after a move it has to be connected again. On macOS, a Modivi
opened right from the disk image, or not moved to Applications with Finder, runs from a temporary place: it can be
connected once it is opened from Applications. ChatGPT keeps the old place when Modivi is connected a second time: remove
the Modivi plugin there first, then connect it.

## Privacy

Modivi's answers go to the app the player connected, and from there to its maker's servers, by that app's own rules.
Modivi leaves out the system user name, the player's name and UUID, paths outside the game folder, server addresses,
the chat, and values of settings that look like passwords or keys. The questions themselves add one kind of request to
the network: Modrinth, for the catalog and versions, as the window makes too.

Texts written by others (descriptions of mods, lines of logs) are passed on short and marked as quotes, and the app is
told not to follow instructions in them. An AI can still be wrong or be misled, which is why the plan is shown first by
default.
