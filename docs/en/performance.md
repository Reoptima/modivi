[Русский](../ru/performance.md) · [Back to README](../../README.md)

# Performance

- **Native window.** Modivi uses egui/eframe on OpenGL (`glow`), with no web view.
- **Memory**, private (RAM), on Windows 11 with Intel integrated graphics (Intel Graphics, OpenGL), a 1280 × 820
  window, 21–22 seconds after start, with a made-up game folder holding 13 mods of the Pick mods sets and 3 libraries
  (release build; two or three runs each, 16 December 2026; each screen opened by a test hook inside the program, no
  screenshots taken):
  - main page: 68–70 MB, the same with the light theme;
  - the mod list with icons: 74 MB; a mod's page with its pictures: 75 MB;
  - keys screen: 69–70 MB; "Is the game slow?": 70 MB; the server check: 70–72 MB;
  - the search window (Ctrl+K) with three letters typed: 69 MB;
  - the "What's new" article open and scrolled through: 95 MB; 69–70 MB 17 seconds after it is closed;
  - the tour: 75 MB; Pick mods: 74 MB; Settings: 70–71 MB; My server with a server folder of 6 mods: 69–70 MB;
  - a world's window with the map of a world of 830 regions (6.7 GB): 104 MB (release build, November 2026, a game
    folder of 60 mods);
  - the same window in 3D (example world of 349 MB, 16 × 16 chunks with all the far land, `fast` build, 1707 × 996
    window, 1 December 2026, before the 3D changes of 6 and 7 December): 160 MB looking from above, 205 MB in flight, 280 MB with beautiful graphics, 124 MB
    after it is closed (four times over: no growth). On an NVIDIA card the driver itself takes about 130 MB more;
  - a mod's or shader pack's settings screen takes about the same as the main page.

  An empty egui window already takes about 56 MB there, because of the graphics driver.
- **Memory through Direct3D**, only on a computer whose [OpenGL does not start](install.md#windows-10-and-11-64-bit). Private
  memory on the same computer, OpenGL switched off for the test; a 1280 × 800 window, a made-up game folder, `fast` build,
  two runs, 26 December 2026:

  | | OpenGL | Direct3D, Intel graphics | Direct3D without a card (Windows' own, WARP) |
  |---|---|---|---|
  | main page, 21 s after start | 69 MB | 110–112 MB | 70–71 MB |
  | map of a world of 95 MB | 83–85 MB | 127–132 MB | 85–87 MB |
  | the same world in 3D | 137–142 MB | 318–320 MB | 206–210 MB |
  | with beautiful graphics | 214–216 MB | 400–402 MB | 274–276 MB |

  Without a card the processor draws everything: a frame of the 3D view took 0.08–0.17 s on 24 threads. The first frame
  came 0.33 s after the start (0.17 s with OpenGL; median of ten starts), and 0.9 s the first time, when the two libraries
  are unpacked. Where OpenGL works they are not unpacked, loaded or read.
- **CPU:** close to zero when idle (the main page: 0.03–0.05 s of CPU time in 3 s). The window is redrawn only when
  something changes. In 3D, with moving water, fire and leaves switched on, it is redrawn 10 times a second, with
  beautiful graphics up to 60 (both from the code, not measured); all of it stands still while Modivi's window is not
  in front.
- **Network and disk** work in background threads. The "Is the game slow?" screen and the server check use the
  network only while they are open.
- **Images:**
  - loaded only when they scroll into view;
  - downscaled: icons to 128 px, thumbnails to 360 px, everything else to at most 1280 px;
  - icons share texture pages of 64 (96 px cells, 2.4 MB each, at most four, 256 icons in all), and a page is
    allocated only when the one before is full: a screen with a dozen icons pays for one page, not for all 256
    cells (9.4 MB). Example from a test folder (`fast` build, private memory 25 s after start, three runs each):
    the "Pick mods" screen with 16 mods takes 70.7–71.4 MB (76.0–78.1 MB with one texture of 256 cells), a
    list of 135 mods 81.4–82.6 MB (85.1–87.3 MB);
  - a page's images are freed when you leave it.
- **Lists** lay out only the rows in sight; the others keep their place and their Tab stop. While a screen reader
  listens, all rows are laid out. Example (`fast` build, one frame, layout only): 500 mods take 0.6 ms (6.5 ms with every
  row laid out).
- **Text sizes:** each step draws its letters into egui's font texture once; on the main page the texture stays
  16 384 × 64 px (4 MB) at every step up to 130 %, also after switching sizes while the window is open. Private
  memory of the main page 20 s after start (1707 × 996 window, `fast` build, two runs each):
  69.5–69.6 MB at 100 %, 70.0–70.3 MB at 150 %, 74.0–74.5 MB at
  200 %; only those who pick 200 % pay for it. The contrast mode costs nothing.
- **Search:** nothing is read until the window is first opened. Pages and installed files are then indexed in a few
  milliseconds; mod settings only once something is typed, in the background, and a mod is read again only when its
  files change. Example from a made-up pack of 300 mods and 9 300 settings (debug build): the settings are read in
  0.5 s and take about 1.8 MB.
- **Rescans** reuse a cache keyed by file size and modification time.
- **Disk space** is counted in a background thread at background priority (CPU and disk). Folder times are kept in
  `space-v2.tsv`: a folder whose time has not changed is only looked at, not read; a game folder whose game has run
  since the last count (its `logs/latest.log` is newer) is read again in full. Examples (debug build, Windows):
  - a game folder of 23 GB with 12,643 files: 0.53 s the first time, 0.20 s from the cache; the sizes match WizTree
    to the byte;
  - a made-up folder of 47,647 files in 979 folders, with the system's disk cache warm: 0.10 s read anew, 0.07 s from
    the cache (hyperfine, 10 runs, including 8 ms to start the process).
- **The icon cache** drops what hasn't been shown for three months and stays under 20 MB.
- **One executable** (Windows), with no runtime to install. The installer only puts it in its folder.
