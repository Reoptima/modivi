[Русский](../ru/search.md) · [Back to README](../../README.md)

# Search everything (Ctrl+K)

One search over the whole program, opened with Ctrl+K or the magnifier at the top of the menu: pages and actions,
installed files, single settings of mods with their current values, and the same words on Modrinth. It tolerates
slips and words typed in the wrong keyboard layout.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../screenshots/en-search.webp">
  <img src="../screenshots/en-search.gif" alt="Ctrl+K: zoom is typed; single settings of the Zoomify mod with their values and the mod itself are found; Enter opens the setting among the mod's settings" width="960">
</picture>

## How the search works

One search window over the whole program, opened with Ctrl+K (Cmd+K on a Mac) or the magnifier at the top of the side
menu. As you type it lists, in groups:

- **Pages and actions.** Search opens Modivi pages including “More tips”, “Questions and answers” and “Support Modivi”.
  You can also choose “Play” or “Check again”. Enter a name or keyword in the app language or in English.
  For example, “undo” finds the change history and “lag” finds “Game is slow”. Each result shows where to find
  the page without search.
- **Installed files:** mods, resource packs, shaders and data packs, by name, mod id and author. Icons appear once the
  mod list has loaded them; until then the first letter is shown, so the search never loads an icon texture
  (2.4 MB for each page of 64 icons) by itself.
- **Mod settings:** single settings from the files in `config/`, named as the mod's settings screen names them, with
  their current value. Picking one opens the mod's settings with just that setting shown. They are searched from three
  typed letters (two Chinese, Japanese or Korean characters).
- **Modrinth:** the last row searches the catalog for the same words.
- **`@mod`:** keeps the search to an installed mod and its settings (`@sodium fog`); pages, actions and Modrinth are left
  out. After `@` the installed mods are offered, with how much each would add.

**Overhead.** Until the search has been opened, it reads nothing from disk. Mod settings cost the most: each mod's jar
is opened for its language files. So they are read in the background and only once three letters are typed, re-read only
for mods whose files changed, kept as one text per mod (16 bytes per setting pointing into it), and let go after the
window has been closed for two minutes. On a real 135-mod pack (9,611 settings) they take 1.7 MB and are read in about a
second (debug build).

The keyboard does everything: arrows (or Tab) choose, Enter opens, Esc closes. Matching is Modivi's own, about 240
lines and no library: every word must be found, in any order, as a whole word, the start of one, inside a longer one,
or with a slip (a letter wrong, missing, extra, or two swapped); case and accents are ignored, and keys such as
`showFoodValues` are split into words. Words typed with the wrong keyboard layout are recognised for Russian and
Ukrainian ("ыщвшгь" finds Sodium), and the window says what it searched for. Typing through an input method (Chinese,
Japanese, Korean) has not been tried yet.
