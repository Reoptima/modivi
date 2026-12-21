# Contributing to Modivi

Thank you for helping. Modivi is for players who are not technical, from children to adults. Whatever you change,
the window must stay clear and safe for their files.

## Translations

All the words of the window are in `i18n/<language>/<file>.ftl`, in [Fluent](https://projectfluent.org). Each
code file has its own `.ftl` file. New ids are added to `i18n/ru/` first: the tests compare every other language
with that folder, and its `#` comments say where each text shows and what each `{ $value }` is.

When you translate:
- **Write plainly, as an experienced player would explain it:** short sentences and everyday words, without talking
  down. Keep the words the Minecraft community uses in your language ("mod", "library", "resource pack").
- **Name the game's buttons and screens as the game itself does in your language.** Use the game's own
  `lang/*.json` words.
- **Keep the ids, the `{ $values }` and the attributes (`.tip`, `.text`…) the same as in Russian.**
  - A value that is only another text's id, such as `{ speed-title }`, takes that text's words: one page has one
    name everywhere. Keep it as it is. Words several code files show are in `common.ftl`.
  - Plural forms and grammar go in the text with Fluent selectors, never in code.
  - Your language may drop a selector that only Russian needs, or add one it needs itself.
- **Keep labels short.** Menu rows and buttons sit side by side in a narrow window.
- **Use only letters, digits and ordinary punctuation.** The fonts have no emoji and few symbols.

`cargo test --release i18n` checks that every file reads and that the translations use the same values and
attributes as Russian. A language is offered in the settings once 80% of it is translated.

## Code

- Rust 2024, [egui/eframe](https://github.com/emilk/egui) 0.37 with the `glow` renderer: a native window, kept
  light. Please do not bring in web views or heavy libraries. If a new dependency is really needed, say why.
- No window text in code. It goes in the `.ftl` files and is used with `t!("<file>-<id>", name = value)`.
- Long work (network, scanning, installing) runs off the window's thread (`App::spawn` / `App::run`); the result
  comes back as a `Msg`.
- Never delete the player's files: what is replaced goes to `.minecraft/modivi/backup/` with a journal, so it can be
  undone. Download only from `cdn.modrinth.com`, and check the SHA-1.
- Comments are short, in English, and say *why*.
- Animations are short (about half a second), play once, and use `ui::anim()`, which turns them off when Windows'
  animation effects are off.

## Checks

```
cargo build --release      # no warnings
cargo test --release       # all tests; add `-- --include-ignored` for the ones that use the network
```

Tests write only to temporary folders, never to a real `.minecraft`.

`tools/shot.ps1` starts the program, takes a picture of its window and measures its memory:
`powershell -File tools/shot.ps1 -Exe <exe> -Out <png> [-Folder <game folder>] [-Clicks "x,y;key:39"]`.
Count the memory by the `settled` line, 20 seconds after the start: the graphics driver holds extra memory during
the first seconds.

## Licence

By contributing you agree that your work is published under the GNU General Public License v3.0 or later, like the
rest of Modivi.
