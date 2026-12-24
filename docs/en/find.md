[Русский](../ru/find.md) · [Back to README](../../README.md)

# Find something new

Modrinth's catalog of mods, resource packs, data packs and shaders, limited to what fits this game version and loader,
with Modrinth's filters and **Hide installed**. Before a mod goes in, Modivi works out what it would bring (the fitting
version and its required dependencies) and checks all of it as if it were already installed.

![Find something new: mods for this game by category, the installed ones marked (example mods)](../screenshots/en-catalog.webp)

## The catalog and the pre-install check in detail

- **Modrinth's catalog** of mods, resource packs, data packs and shaders, filtered to your game version and, for
  mods, your loader. Both come from the game being checked; they are shown, not chosen. Required dependencies are
  installed with the mod.
- **Filters as on Modrinth's site:**
  - the categories of each kind, with Modrinth's own icons (their SVG outlines are drawn natively, no SVG library);
  - resource packs: also what they change and their resolution; shaders: their features and performance impact;
  - mods: where they run, in the game (so any server can be joined with them) or on the server;
  - sort by relevance, downloads, newest or recently updated.
- **Hide installed.** Leaves out what this game already has, switched-off files included. Projects are matched by
  their Modrinth project, not by file name, and excluded on Modrinth's side (`project_id!=` facets), so the total
  and the pages stay right. The choice is remembered.
- **Data packs** are those that also ship as a mod for your loader (`all_project_types:datapack`). They go into
  `mods` and work in every world.
- **Results** show the icon, title, author, description, categories, downloads and when the project last changed.
- **Requests:** the category list is fetched once per session (`/tag/category`); a search runs on Enter, on a
  filter change, or 0.6 s after typing stops.
- **Does it fit?** A project's page opened from the catalog or by a link says, beside "Install", whether it has a
  version for this game: "Fits 26.3 — Fabric 0.20.1" (an example) or "No version for your game". Told by the game
  versions and loaders the project page lists, which Modrinth sends with the page anyway; the pre-install check then
  looks at the very version.
- **Pre-install check.** Before a mod goes in, Modivi works out what installing would put in: the newest version that
  fits, then its required dependencies. Where a mod names the exact version of a dependency and that version fits the
  game, that version is taken. Their metadata is read with range requests, and then the same reckoning runs as
  [before an update](my-mods.md): over the new mods, the installed ones and their updates at once.
  - **Everything fits:** a small window with the mod, its version and what is installed along with it.
  - **There is something to decide:** a window in two parts, like the one for updates. On the left are the new mods and
    the updates of those mods the new one cannot do without; on the right, the cause and what mends it. Only the mods
    needed for this are updated.
  - **An installed mod is in the way.** The window names it and the rule by which the two do not go together. If
    everything goes in without it and no other mod needs it, there is a "Turn off … and install" button. Modivi itself
    never ticks an installed mod to be switched off or removed.
  - **A newer loader is needed.** Fabric Loader and Quilt Loader are updated along with the installation, under a tick
    of their own; mods the new loader does not suit are named. For Forge and NeoForge, the window gives the version
    needed and a link to the installer.
  - **Another version with nothing changed.** If the new mod would need something updated or switched off, Modivi looks
    through its 24 latest versions for the newest one that goes in with the installed mods in their present versions.
    If there is one, a "Take this version" button appears on the right, and there is a way back to the previous choice.
    This also helps when a [pinned](my-mods.md) mod is in the way: Modivi does not update those by itself. Example
    (December 2026): Distant Horizons 3.5.0 needs a newer Iris, which Voxy does not work with, while version 3.3.4 goes in
    beside all of them.
  - **The mod is here already** (under another file name or as another project): the window says so, and a second copy
    is not installed.
  - A resource pack or a shader may require mods, too: Patrix 32x, for example, brings Entity Texture Features, Entity
    Model Features and Continuity. They are listed in the same window and checked. If the game has no loader, or a mod
    has no version for it, Modivi says what the pack goes in without and does not hold the installation.
  - If the check is switched off in the settings or Modrinth did not answer, the window says plainly that the mods were
    not checked.
  - Example (December 2026): Just Enough Items for 1.20.1 with Fabric Loader 0.19.3 brings MezzConfig and asks for a
    newer Fabric API and Fabric Loader. The window offers to install the two mods and update the rest with one button.
- **The same wherever a new mod is installed:** the catalog, a mod's page, the list of versions,
  [Pick mods](pick-mods.md), "Is the game slow?" and the "Download …" buttons on the main page and in "My mods". A set
  with no problems goes in at once; if a part of it cannot go in now, the rest does not depend on that part.
- **Files are read whole before they go in.** Once everything is downloaded, Modivi repeats the checks on the files
  themselves. If they show a problem the window did not tell of, the mod and whatever came only for its sake are not
  installed, and the result names the cause.
