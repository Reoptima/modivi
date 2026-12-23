[Русский](../ru/pick-mods.md) · [Back to README](../../README.md)

# Getting started: Pick mods

A couple of questions (the mod loader, how you play, what you want) and a set of well-known mods for this game version,
each checked on Modrinth first, for an empty game or for one that already has mods. When the official launcher's game
has no loader yet, Modivi installs Fabric or Quilt itself as a new installation in the launcher (NeoForge and Forge go
through their own installers, with the steps explained), then the mods: one change, one undo.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../screenshots/en-pick-mods.webp">
  <img src="../screenshots/en-pick-mods.gif" alt="Pick mods: step 1, the mod loader (Fabric, recommended); step 2, what you want in the game: Prettier and Handier ticked, the list of what will be installed grows to Install 14 mods, and a question comes before installing" width="960">
</picture>

![The main page of a game without mods: the card Start playing with mods, with its Pick mods button](../screenshots/en-starter.webp)

## Pick mods in detail

- **Pick mods** asks a few questions and offers well-known mods that fit, for an empty game or for one that already
  has mods. It never opens by itself. The main page's card leads to it, as do a note in Find new, a card in More (Game
  and mods) and Ctrl+K. A game that has mods gets a quiet offer on the main page, with **Not now** and **Don't ask
  again**; it is not shown while the accessibility welcome or the tour is on, and after the tour it waits for the next
  start.
- **The mod loader** is asked only while the official launcher's game has none. Fabric is recommended and picked,
  NeoForge is beside it, Quilt and Forge are under a fold. Each card states facts, with live numbers from Modrinth
  (mods for the game version shown for each loader; NeoForge's for 1.21.1 and Forge's for 1.20.1, where each has the most),
  and links to the loader's own site. Fabric and Quilt are installed by Modivi (see below). NeoForge and Forge patch the
  game with their own installers, so the page explains the steps and links to their site; when the loader's version
  appears in `versions/` (Modivi looks every few seconds), the page comes back on the list with the answers given.
- **How you play and what you want.** "My world for friends" (the game's Open to LAN), "On a server", and Faster,
  Prettier, Handier, New things in the game. The defaults are Fabric and Faster, the set the first start installed with
  one button before. The answers are kept in `settings.json`.
- **The sets.** Each mod is asked of Modrinth for this very game version and loader before it is offered; a beta is
  marked, an alpha is offered only with the alpha update channel. None of them adds blocks or items, so no world comes
  to depend on them. New things in the game has no set: it leads to Find new and its categories.

  | Wish | Fabric, Quilt | NeoForge | Forge |
  |---|---|---|---|
  | Faster | Sodium, Lithium, FerriteCore, Mod Menu, with Fabric API | Sodium, Lithium, FerriteCore, ModernFix, Entity Culling | Embeddium, FerriteCore, ModernFix, Entity Culling, ImmediatelyFast |
  | Prettier | Iris, the Complementary Reimagined shader pack, LambDynamicLights | the same | Oculus, Complementary Reimagined |
  | Handier | Xaero's Minimap and World Map, JEI, Jade, AppleSkin, Mouse Tweaks, Zoomify | the same | Xaero's Minimap and World Map, JEI, Mouse Tweaks |
  | My world for friends | e4mc, Simple Voice Chat | the same | Simple Voice Chat |

  On macOS **Faster** also offers Slipstream, which presents frames through the macOS compositor, and GLA, which
  gives the game OpenGL 4.6 instead of Apple's 4.1 (macOS 15.4 or later; part of its code is closed, so it is not
  ticked). Neither is offered next to a mod that draws through Metal itself (Metallum, MetalRender, Pure Metal).

  For Minecraft 26.3 (checked on 19 November 2026) Forge has none of its speed set out; the page says so and links to
  "Is the game slow?".
- **Who needs a mod** when playing together is Modivi's own table, not Modrinth's `client_side` and `server_side`
  fields: e4mc declares itself required on both sides, but only the host needs it, and its connection goes through
  its author's relay servers; Simple Voice Chat declares both sides optional, but works only when everyone and the
  server have it, over LAN and not through e4mc. It is never ticked by itself. On a server, JEI shows recipes only if
  the server has it too, and some servers forbid a minimap's radar: both are said next to the mod.
- **Only what is missing.** A job done already is not offered again: a map (JourneyMap, VoxelMap, FTB Chunks),
  recipes (REI, EMI), block info (WTHIT, The One Probe), shaders (Iris, Oculus, OptiFine, any shader pack), voice
  (Plasmo Voice), a world over the internet (World Host, Essential), zoom, the inventory, and the jobs of the mods for
  speed of "Is the game slow?" (OptiFine counts as a renderer). A mod of the sets that is installed but switched off is
  switched on, not downloaded again. A mod an installed one declares incompatible, or that declares an installed one
  so, is not offered.
- **One change.** A first start (the official launcher, no loader): the game version shown; if the loader or
  Fabric API is not out for it, the newest stable one that both are out for, and the page says so; the loader installed the way the Fabric installer does (the version JSON and an
  empty jar in `versions/`, a new installation in `launcher_profiles.json` with "last played" set to now, which is how
  the launcher picks the one it opens with); then Fabric API and the mods, after a question. On the first Play the
  launcher fetches the game (if it is not there yet), its libraries and assets itself. **Install** on a mod in Find new
  leads here first in a game with no loader: without one the mod would not work. For a game with mods, the whole set first goes through
  the pre-install check of Find new at once (the files' metadata read without downloading them); a window appears only
  if it finds something. Either way it is one entry in "What Modivi changed", and one undo. If the loader cannot be
  installed, the mods are not touched.
- **The shader pack** is switched on after installing; `config/iris.properties` is kept in the same entry, so the
  undo puts Iris's settings back. Its line on the page says where to switch it off.
- **Other launchers'** instances change their loader in that launcher: the page says so, and for an instance without
  a loader, where to add one. Modivi does not change the loader in those launchers' files.
- **A launcher never opened.** Without `launcher_profiles.json` Modivi asks to open the launcher once and sign in,
  with a button that opens it.
