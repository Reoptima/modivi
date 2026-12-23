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
- **Pre-install check.** Before a mod goes in from the catalog or from its page, Modivi works out what installing
  would put in: the newest version that fits, then its required dependencies. Where a mod names the exact version of
  a dependency and that version fits the game, that version is taken. Their metadata is read with range requests,
  and the same checks as before an update run as if they were installed.
  - Before anything is installed the plan is shown, also when the check found nothing: the files, their versions and
    required dependencies, and a tick for each repair offered with it (a library update, a missing mod, a newer
    loader).
  - A resource pack or a shader may require mods, too: Patrix 32x, for example, brings Entity Texture Features, Entity
    Model Features and Continuity. They are listed in the same plan and checked. If the game has no loader, or a mod
    has no version for it, Modivi says what the pack goes in without and does not hold the installation.
  - It follows the pre-update check setting.
  - Example (November 2026): Iris 1.11.7 for 26.3 asks for Sodium 0.9.2, while the newest Sodium, 0.9.3-beta.5,
    declares that it breaks Iris up to 1.12.0. Installing Iris now brings the Sodium it names.
