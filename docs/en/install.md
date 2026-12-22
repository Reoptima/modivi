[Русский](../ru/install.md) · [Back to README](../../README.md)

# Install: Linux, macOS and the command line

## Linux and macOS (experimental)
These builds come from GitHub Actions and pass the same tests. The macOS build was checked on one Mac (Apple M5,
macOS 27); nobody has used the Linux build for real yet. Please [report](../../../../issues) how it goes.

- **Linux (x86-64):**
  - unpack `modivi-linux-x86_64.tar.gz` and run `./modivi`;
  - it needs OpenSSL 3 and X11 or Wayland; the file window, the desktop portal (`xdg-desktop-portal`) or zenity;
  - it looks for the game in `~/.minecraft`, and in `~/.var/app/com.mojang.Minecraft/.minecraft` for the Flatpak
    launcher;
  - other launchers' instances: Prism Launcher in `~/.local/share/PrismLauncher` or the Flatpak one, ATLauncher in
    `~/.local/share/atlauncher`, CurseForge in `~/Documents/curseforge/minecraft`.
- **macOS 11+ (Apple silicon: M1 and later):**
  - unpack `Modivi-macos.zip` and move Modivi to Applications;
  - the app is not signed with an Apple Developer ID and not notarized by Apple, so macOS stops it the first time it
    is opened. How to open it depends on the version of macOS:
    - **macOS 15 Sequoia and later:** Control-click → **Open** no longer gets past this check
      ([Apple](https://developer.apple.com/news/?id=saqachfa)). Open Modivi once and close the warning. Then, within
      about an hour, go to **System Settings → Privacy & Security**, scroll down to **Security**, click
      **Open Anyway** next to the message about Modivi and confirm: the warning comes back with an **Open** button,
      and macOS asks for your login password. From then on Modivi opens like any other app (Apple:
      [Open a Mac app from an unknown developer](https://support.apple.com/guide/mac-help/mh40616/mac),
      [Safely open apps on your Mac](https://support.apple.com/en-us/102445));
    - **macOS 14 Sonoma and earlier:** in the Finder, Control-click Modivi, choose **Open**, then **Open** again
      ([Apple, macOS 14](https://support.apple.com/guide/mac-help/mh40616/14.0/mac/14.0));
    - **if macOS says that Modivi "is damaged and can't be opened"**, there is no **Open Anyway** for it. Apple
      names a changed or damaged file as the cause, so first check the download: `shasum -a 256 Modivi-macos.zip`
      must print the same checksum as the `Modivi-macos.zip` line of the release's `SHA256SUMS.txt`. If it does,
      the file is the one that was published, and this command removes the mark macOS puts on downloaded files,
      which is what makes it check the app
      ([Apple Developer Technical Support](https://developer.apple.com/forums/thread/713051)):
      `xattr -dr com.apple.quarantine /Applications/Modivi.app`. Do this only for a copy from this repository's
      releases;
  - it looks for the game in `~/Library/Application Support/minecraft`, for Prism Launcher's instances in
    `~/Library/Application Support/PrismLauncher`, and for CurseForge's in `~/Documents/curseforge/minecraft`.

A note from the author: the macOS build asks for these steps because signing it with a Developer ID and having it
notarized take a paid Apple Developer Program membership, 99 USD a year (prices vary by region,
[Apple](https://developer.apple.com/programs/enroll/)); only the membership's Account Holder can create a Developer ID
certificate ([Apple](https://developer.apple.com/developer-id/)). If the project gets support, I will pay for it, and
the macOS build will open like any other downloaded app, after macOS's usual question and without a visit to the
settings.

## Command line
```
Modivi.exe --check                  # run all checks and print them as text, no window
Modivi.exe "D:\Games\.minecraft"    # open another game folder (an instance's game folder works too)
```
