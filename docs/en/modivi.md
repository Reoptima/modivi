[Русский](../ru/modivi.md) · [Back to README](../../README.md)

# Modivi itself

- **What Modivi changed.** Every change with its backup; any of them can be put back, and so can the undo.
- **Settings.** Language, theme, which updates to offer, the pre-update check, Modivi's own updates, the game's memory,
  and on a computer with an NVIDIA card beside another one (Windows) which of them draws Modivi: as Windows decides,
  the light one or the fast one. A card that did not draw the window is let go at the next start.
- **The tour and What's new.** A short tour on the first start, more tips on request, and an article on what this
  version can do.
- **AI apps (beta).** Claude, ChatGPT or another app on this computer may read the state of the game through Modivi and, with
  a separate permission, change it. Off until it is turned on. [What it may do and how](ai-apps.md)
- **Updating Modivi.** At most once a day Modivi asks GitHub for a newer release; it downloads one, checked by SHA-256,
  only when you press **Update**.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="../screenshots/en-undo.webp">
  <img src="../screenshots/en-undo.gif" alt="The last change on the main page (a setting of Zoomify, Enable Scroll Zoom: on → off), Full history with the entries, Put it back as it was on that entry, the question, and the setting is back" width="960">
</picture>

## What Modivi changed

- **What Modivi changed** (the history of changes):
  - any change can be put back, and so can the undo itself;
  - each entry says what was done, worked out from its journal ("Updated: 6 mods", "World “Home” trimmed",
    "Mod settings changed: 2 files"; the example is from the window), with the date and time, the size of its backup,
    and the files it touched under a fold; the sizes are counted in the background; a change made through an
    [AI app](ai-apps.md) says so;
  - an entry of one mod's update names the mod and the version it would go back to, a batch lists its mods; an entry
    whose files were changed again later says so before it is undone;
  - backups are deleted in a mode of their own, one or several at once, after the confirmation of the Disk space
    screen; the total the backups take is shown at the top;
  - several entries can be ticked (with the mouse, or Tab and Space; a screen reader hears each tick by its entry's
    headline), or all at once. Their backups are deleted after one confirmation with one wait, which names what
    deleting them frees. Undone together, they go back one by one, newest first, each as a task of its own with its
    own backup: in one backup, a file two of them move aside (a settings file both changed) would be kept once, the
    second copy over the first. The next undo starts only once the one before went back whole; if one does not, the
    rest are not started, and "Progress" says so;
  - the same file in several entries' backups (a mod installed and undone twice) is stored once: a mod, plugin,
    resource pack, shader pack or data pack file (`.jar`, `.zip`) that is byte for byte one in an older entry
    becomes a hard link to it. Each entry still holds the file and can be undone or deleted on its own; undoing such
    an entry copies the file back, so a file in the game never shares its data with a backup. Settings and worlds,
    which the game writes in place, are never linked. Sizes count each file once, and the confirmation before a
    deletion shows what it actually frees. Where the file system has no hard links (FAT32, exFAT), the copies stay
    as they are;
  - after each change a toast offers **Undo** for 10 seconds;
  - in a world's window, the trim's choices that are not yet written (marks by hand, the way, its settings) are undone
    and redone with Ctrl+Z, Ctrl+Y (or Ctrl+Shift+Z) and two buttons over the map: up to 100 steps, kept as
    differences.

## Settings

![Settings on four tabs; on Mods: which updates to offer, the check before updating and installing, downloads](../screenshots/en-settings.webp)

- **Settings** (a page, from **More** and the gear at the top of the side menu), on four tabs:
  - **Mods**: which releases to offer (stable, beta, alpha; a new choice is applied by a button after a preview, and
    changes no installed file), the pre-update check and reading big modpacks ahead, downloading in small parts;
  - **Appearance and language**: the language, the theme, the playful animations and the festive look, which is snow on
    the logo from 15 December to 14 January (the text size, the contrast and reduced motion are in the accessibility
    section), and on Windows with two graphics cards which of them draws
    Modivi;
  - **Protecting your files**: the wait before deleting, for each kind on its own (backups in What Modivi changed, Disk
    space, the world trim; the question itself is always asked, and **Don't wait any more** under its button switches
    the same wait off), and the wait before a hint the game doesn't give (finding a block all over the world, what lies
    in containers nobody opened);
  - **Game and Modivi**: the game's memory, written to `-Xmx` in the launcher profile (official launcher only), the
    tour, and whether to look for a new Modivi, with a check by hand, and whether to offer its betas too, and
    [what AI apps may do](ai-apps.md).

### Modivi in the Start menu (Windows)

- **Add to the Start menu** in **Settings → Game and Modivi** makes a shortcut; the same place removes it, or fixes it when
  it opens another file. The main page offers this once, and not on the first start.
- If `Modivi.exe` is in Downloads or in a temporary folder, a question comes first. With **Move Modivi to a permanent
  place** ticked, the file is copied to `%LOCALAPPDATA%\Programs\Modivi`, the copy is compared byte for byte and opened.
  The old file is deleted once the new Modivi has drawn its window. If it does not open, everything stays as it was.
- If Modivi is already installed in another folder, that is, a shortcut in the Start menu or on the desktop leads there, the
  file is moved there, so no second Modivi appears.
- If that folder already has a Modivi, the question names its version. When that one is newer, the tick is off.
- **Add a shortcut to the desktop too** in the same question is not ticked at first. Shortcuts in the Start menu and on the
  desktop that led to the old file lead to the new one after the move.
- Mods, worlds and settings stay in the game folder. Modivi writes nothing to the registry. An icon pinned to the taskbar
  has to be pinned again after the move.

## The tour and What's new

- **Getting started.** On the first start, after the Accessibility welcome if it shows, a card offers the language,
  the accessibility options and a tour of the window, which can be skipped. An update does not start a tour again.
  - **The main things**, seven steps: the installation and its check (or how to start with mods), My mods, the
    catalog, Crashes, More and the help buttons. **More tips**: game and mod settings, sharing a pack, the server
    check, a world's map, the history and Settings.
  - The tour shows examples on the highlighted screens, runs no searches and changes no files. It can be left and
    resumed where it stopped. For screen readers each step is a dialog with its title, text and step number.
  - **Try an example**: a practice update and undo on a made-up mod, kept in memory, apart from the real queue and
    backups.
- **Questions and answers.** Select **?** and type a keyword such as “crash” or “update”. The search covers
  24 questions in four groups and a glossary.
  Each article gives the result, the steps and what to check if they fail, with a button to the place where it is
  done when there is one. Help, the tours and What's new are also on More and in Ctrl+K.
- **What's new.** After an update Modivi shows an illustrated article stored in the app. Open it again from Help,
  More or Settings → Modivi updates.

## Updating Modivi

- **Which version is installed.** The version number is in the side menu, to the right of the buttons under the name, and
  at the bottom of More; Ctrl+K finds it by the word "version" too. Pressing it opens Settings → Game and Modivi at
  "Modivi updates". A build from the source between releases has `-alpha` after the number of the next one: `0.1.3-alpha` is
  newer than 0.1.2, older than the betas and the release of 0.1.3.
- Once a day at most, in the background, Modivi asks GitHub for the latest release of its repository and compares it
  with its own version. The check can be turned off in the settings, and run by hand there.
- **Stable versions and betas.** Only stable versions are offered unless **Offer beta versions of Modivi too** is ticked
  in Settings → Game and Modivi. With it, Modivi asks for the list of recent releases instead of the latest one and
  offers the highest version in it: 0.2.0-beta.10 comes after 0.2.0-beta.2, and the stable 0.2.0 after both, so a
  player on a beta gets the stable version too. The note, the window and the settings say when a version is a beta.
  - Changing the choice drops the version found and, if the daily check is on, looks again at once. A download under way
    and a version already in place are not affected.
  - With the choice turned off on a beta, Modivi stays on it until a newer stable version is out. It neither goes back
    to an older version by itself nor suggests it.
  - **Going back from a beta.** Next to the choice, once it is off, there is a **Go back to stable …** button with the
    number of the latest stable version. After a question it is installed the way an update is: the file is checked by
    SHA-256 and replaces the program, and if it does not open, the beta is put back. Mods, worlds, settings and the
    records in What Modivi changed with their copies stay. What was new in the beta is not in the stable version. While
    changes are queued or were left unfinished, the button in that window is off: the older version might not be able
    to read them.
- A newer version shows a quiet note at the bottom of the side menu. Its window shows the release notes and an
  **Update** button. Nothing is downloaded until it is pressed.
- The file for the system (`Modivi.exe`, `modivi-linux-x86_64.tar.gz` or `Modivi-macos.zip`) is downloaded next to
  the running exe and checked twice: its SHA-256 must match the line in the release's `SHA256SUMS.txt`, and the
  SHA-256 GitHub itself keeps for the file (the asset's `digest`) when there is one. A file that does not match is
  deleted and nothing changes. Only files under `https://github.com/<repository>/releases/download/` are taken.
- Nothing is lost: the running exe is renamed to `<name>.old`, the new one takes its name, and **Restart** opens it
  with the same game folder. The new version deletes the old file only after it has drawn its first frame; if it
  closes before that, the old exe is put back. Not restarting is fine too: the new version opens on the next start.
- On macOS the whole `Modivi.app` is replaced this way, not the program inside it, so the app's signature stays whole.
  This has not been tried on a real Mac yet.
- Drafts are never offered, and a beta's files are checked the same way as any others. SHA-256 is computed by Modivi's
  own ~50-line implementation of FIPS 180-4, tested against the standard's examples, rather than an extra crate.
- Where the exe's folder cannot be written to (for example under `Program Files`), or the release has no file for
  this system, Modivi links to the release page instead.

## Also

- **Running game:** Modivi detects it and does not touch files until the game is closed.
- **One window to a game folder.** A second start brings the open window forward and closes. Another game folder opens in
  a window of its own. The open window holds `modivi/open.lock`, and the system lets go of that file with the program,
  even after a failure. Where the file cannot be held (some network drives, a read-only folder), Modivi just opens.
- **If Modivi fails.** An error inside Modivi closes it and leaves a report, `modivi/crash.txt`: the version, the system,
  the graphics card, the place in the code and the words of the error. The home folder's path is written as `~`, the
  game's as `<game folder>`. The next start says so in one line on the main page, once, with **Show the report** and
  **Report a bug**. If the window had not been drawn yet, a system message says it at once. Modivi does not send the
  report anywhere.
- **Reporting a bug.** **More → Report a bug** opens the form on GitHub in the browser. The versions of Modivi, the system,
  the game and its loader, and the launcher's name are filled in through the page's address. File paths and the names
  of worlds and mods are not. Nothing is published until you send the form.
- **Settings and lists in `modivi/`** are written to a temporary file that then takes the old one's place, so a power cut
  in the middle does not leave half a file.
- **Supporting Modivi.** Open **More → Support Modivi**, or search for Ko-fi or Patreon with Ctrl+K. You can open the
  repository to give it a star, copy the link or suggest an idea. You can support development on
  [Ko-fi](https://ko-fi.com/reoptima) or [Patreon](https://www.patreon.com/c/Reoptima). All features are free. Links open in your browser only when selected.

A small note at the bottom of the home screen can appear from the second launch, after two successful changes.
One batch update is one change, regardless of the number of mods. Checking for updates, updating Modivi itself,
cancelled work and failed changes do not count. The note waits until the app is idle, with no launch errors or
crash on the home screen.

**How to support** opens the card in More. **Not now** dismisses the reminder. The next reminder can appear
at least 90 days after the last one was shown. The app stores a previous-launch flag, a count capped at two and
the last display time locally in `modivi/settings.json`. These settings survive app updates.
