[Русский](../ru/accessibility.md) · [Back to README](../../README.md)

# Accessibility

A light or dark theme, or the computer's (in Settings). Five text sizes up to 200 %, a high contrast mode, reduced
motion and messages that stay until closed (**More → Accessibility**), each following the system until set otherwise.
Navigate with the keyboard. Modivi uses AccessKit to expose control names, roles and states to screen readers.

<p>
  <img src="../screenshots/en-access.webp" alt="Accessibility: high contrast mode on and text at 150 %" width="49%">
  <img src="../screenshots/en-light.webp" alt="The main page in the light theme" width="49%">
</p>

## Theme, contrast, keyboard, screen readers and text size

- **Theme.** Light, dark, or the same as the computer (the default). "Same as the computer" follows the system setting
  through the window system (eframe/winit) and changes along with it while Modivi is open.
- **Status colours** (red, orange, blue, green) have a deeper shade on the light theme, so coloured text keeps a
  contrast of at least 4.5 : 1 on white, as it does on the dark page.
- **Contrast.** White text on coloured buttons and counters reads at least 4.5 : 1: the fill is deepened as far as
  needed, its hue kept. The edges of checkboxes, radio buttons, text fields and buttons, and the green edge of the
  chosen filter and tab, are at least 3 : 1 against the page, windows and cards in both themes (WCAG 2.2, 1.4.11).
  A test checks these numbers. The smallest text is 12 points, the minimum Windows uses.
- **Words explained.** Harder words the community uses (client pack, port, chunks, JVM Arguments and others) are
  underlined with dots and explained on hover or from the keyboard.
- **Keyboard.** Tab and Shift+Tab go through buttons, switches, tabs, filters and list rows; Enter or Space presses.
  A row of a list is gone through from left to right (the row, its tick, "Update", its settings, its switch), and the
  list scrolls to the row reached.
  The element reached has a 2-point ring around it only while the keyboard is in use, like `:focus-visible` in a
  browser: Tab or an arrow brings it, a press of the mouse takes it away. A text field clicked keeps its caret and
  gets no extra ring. Tab to a button to read its tip. Queue details show both project and file names.
  In a world's window Tab
  also reaches the dimensions, the lists, the height and the zoom, and the map itself moves with the arrows and zooms
  with plus and minus while it has the focus. Links inside a mod's description, which only a pointer can click, are
  put under the paragraph as links of their own while the keyboard is on it.
  A deletion question starts on Cancel, even with the delay disabled. Release the key, select the action
  and press again. The countdown in the label and description shows the time remaining.
  A world opens with focus on the map. When trimming with a frame, click two corners or press Enter at each.
  Arrow keys move the centre by one chunk. Esc cancels the first corner. See [trimming](worlds.md).
  Closing help returns focus to the button that opened it. When the list changes order, focus follows the file.
  If the file disappears, the next switch does not inherit its focus.
  The pages behind **More** (and a mod's page) start with "Back"; Alt+Left and the mouse's back button do the same,
  as in Windows' own apps, unless a window is open over the page or a text field has the keys. "Back" returns to the
  page the one shown was opened from. A page opened from the keyboard, or while a screen reader listens, puts the
  focus on "Back", so Tab goes on from the page's top and a screen reader hears that the page changed. Page titles
  and the headings of their parts are headings for a screen reader, which can jump between them.
- **Alternatives to dragging.** Files are picked in the system's own file window,
  opened in Downloads, any folder allowed: Explorer's on Windows, NSOpenPanel on macOS, the desktop portal (or
  zenity) on Linux, through the `rfd` crate. Downloads is the system's own folder: Windows' known folder wherever it
  was moved, on Linux the one `~/.config/user-dirs.dirs` names in the desktop's language (`~/Загрузки` in Russian).
  Exports go there too. Shortcuts are named as the keyboard has them: Cmd on a Mac, Strg in German. Buttons of
  Windows' own windows that the texts quote ("Allow access") are given in Windows' display language, which may
  differ from the window's. It waits off the window's thread, so the window keeps drawing. The
  pack picture has "Paste picture", which does what Ctrl+V does. A world's map and its 3D view have buttons that move
  them as dragging does, behind "Movement buttons"; whoever may need them sees them from the start. Dropping files
  onto the window still works.
- **Screen readers and voice control.** The window is exposed through AccessKit: UI Automation on Windows, AT-SPI on
  Linux, NSAccessibility on macOS. The side menu and list tabs are exposed as tabs with
  their counts, a mod's switch by the mod with its on/off state, a list row by the mod, its version and whether it is
  off, a window by its title. Buttons repeated on every entry of "What Modivi changed" name the entry they act on;
  a button that is enabled after a wait says so. The message at the bottom is a live region.
  Announcements depend on the reader and its settings. Hover or keyboard focus extends the display time,
  even after a gap between frames. New messages wait their turn. With “Messages stay until closed” enabled,
  dismiss the current message to read the next one. The download queue announces changes of state.
  The current byte count is available separately on the progress indicator.
  A test builds the tree
  without a window and fails on any focusable element without a name on the first page, in the mod list, on **More**,
  in Settings and "Share a modpack", in the accessibility section and its welcome, and in a world's window. The tree is built only while a screen reader asks for it: without one it costs no memory or CPU
  time. AccessKit adds about 0.3 MB to the exe.
- **Narrow window.** The row of tabs above a list drops its counts, and then its names (shown on hover), so it is
  never wider than the page. **More** shows its places as cards (three or two across) while each card has 380 points
  for its whole line, and as a list otherwise: with large text or in a narrow window. Pages of settings and rows are
  at most 1000 points wide, so a button stays near what it is for.
- **Low window.** When the side menu's words do not fit under each other (large text, a small screen), the menu turns
  compact: 72 points wide, its rows and buttons icons alone, their names in tips and for screen readers, a count a
  dot, "Play" an icon. Measured from the height the full menu took, so the menu does not change from page to page. No
  scroll bar.
- **Text size.** Five fixed steps: 100, 115, 130, 150 and 200 % (WCAG 1.4.4 and Xbox Accessibility Guideline 101
  ask for 200 %). Until one is picked, the step nearest the system's own text size is used: Windows' "Text size"
  (`UISettings.TextScaleFactor`), GNOME's text scaling; macOS has no such system-wide setting. The whole window
  scales with the text, so buttons and pictures grow too. Long confirmations scroll separately from their buttons in a low window. Ctrl with plus or minus moves a step,
  Ctrl with 0 goes back to the system's size. With larger text the smallest window stays 900 × 560 at that size;
  where even that does not fit, the main page puts its buttons under the words instead of beside them, and a world's
  window narrows its search field or puts the dimensions under it.
- **Accessibility section** (More → Accessibility, also found by Ctrl+K; a line in the settings leads there). Each
  setting follows the system unless set otherwise; the system is read at start and when the window is returned to,
  never polled:
  - **High contrast mode** uses separate palettes for both themes. Tests check a ratio of at least
    7 to 1 for the main text and edge colours, focus ring, switch knob against its track and Disk space segments.
    The switch knob has at least 3 to 1 contrast against its track in ordinary mode. It turns on by itself with a Windows contrast theme, macOS' "Increase
    contrast", or the desktop portal's `contrast` key on Linux.
  - **Reduce motion**: as the system, always or never. The system's setting is Windows' "Animation effects", macOS'
    "Reduce motion", or the portal's `reduced-motion` key (GNOME's `enable-animations` where there is no portal).
    Page transitions become immediate and the waiting indicator stays still. The playful ones also have their own switch in **Settings → Look**, on by default;
    with it off, only the motion that shows what changed is left.
  - **Messages stay until closed**. Otherwise a message at the bottom lasts 5 s (10 s with "Undo"), or as long as
    Windows keeps its notifications if that is longer.
  - A line on the screen readers Modivi works with (NVDA, JAWS and Narrator on Windows).
- **Welcome.** When the system has any of this on (or a screen reader runs), a window says so once, on the first
  start before the tour or after an update before "What's new", with a tick per setting to keep it in Modivi.
  Settings are named by what they do, not by who might need them.
