[Русский](../ru/install.md) · [Back to README](../../README.md)

# Installation and the command line

## Windows 10 and 11 (64-bit)
The [latest release](https://github.com/Reoptima/modivi/releases/latest) has two files for Windows, with the same program
in both:

- **`Modivi-Setup.exe`, the installer.** It adds Modivi to the Start menu and to **Installed apps** in the Windows
  settings. It installs for your user only and asks for no administrator rights. A desktop shortcut is made only if you
  tick its box.
  - The first installation lets you choose the folder; `%LOCALAPPDATA%\Programs\Modivi` is offered. A folder that cannot be
    written to without administrator rights (`C:\Program Files`, for example) is refused: Modivi could not update itself
    there.
  - If Modivi is installed already, the installer does not ask and uses the same folder. To change it, uninstall Modivi and
    install it again: mods, worlds and settings stay.
  - Without windows: `Modivi-Setup.exe /VERYSILENT /DIR="D:\Programs\Modivi" /DESKTOP=1`. `/DIR` counts only for the first
    installation, `/DESKTOP=1` adds the desktop shortcut.
- **`Modivi.exe`, a single file.** It runs from any folder without installation. A button in Modivi itself puts a shortcut
  in the Start menu: it is offered once on the main page and stays in **Settings → Game and Modivi**. If the file is in
  Downloads or was opened right from an archive, Modivi offers to move it to the folder the installer uses. If Modivi is
  already installed in another folder, it goes there.

Both keep their settings, backups and history in the game folder (`.minecraft\modivi`), so you can change from one to the
other. Modivi [updates itself](modivi.md#updating-modivi) either way: there is no need to run the installer again. That is
also why **Installed apps** shows Modivi without a version.

- **The first start.** The files have no digital signature yet, so Windows may stop them with the message "Windows protected
  your PC". If you downloaded the file from this repository's releases, click **More info**, then **Run anyway**
  ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation)).
- **If OpenGL does not start.** Modivi draws its window with OpenGL 2.0 or later, which comes with the graphics driver. On a
  computer without it, Modivi starts itself once more and draws the same window through Direct3D 11 (a card of Direct3D
  10.1 or later, or Windows' own software one). There is nothing to choose: every start tries OpenGL first, so once the
  driver is updated, Modivi uses OpenGL again. For Direct3D it unpacks two libraries (ANGLE) into
  `.minecraft\modivi\direct3d`; they are removed at the next start with OpenGL. The window takes
  [more memory](performance.md) this way.
- **If the window does not open** either way, a system message names the graphics card, its driver with the version and
  date, the error Windows gave, and what to do. Most often the driver has to be updated: the message has a button to the
  site of the card's maker (Intel, AMD or NVIDIA). **Copy** puts the whole text on the clipboard, **Report a bug** opens the
  form on GitHub with it. There are no names or file paths in it.
- **Smart App Control in Windows 11**, when it is on, may block a program without a signature, and it has no exception
  for a single program
  ([Microsoft](https://support.microsoft.com/en-us/windows/smart-app-control-frequently-asked-questions-285ea03d-fa88-4d56-882e-6698afdb7003)).

### Remove Modivi
- **Installed with the installer:** Windows settings → **Apps** → **Installed apps** → Modivi → **Uninstall**. If Modivi is
  open, a message asks to close it. Other files in Modivi's folder stay.
- **The single file:** delete `Modivi.exe`. If you added it to the Start menu, first click **Remove from the Start menu** in
  **Settings → Game and Modivi**; the path of the file is shown there.

Mods, worlds, backups and the history of changes stay in the game folder either way. What Modivi keeps there for itself is
in `.minecraft\modivi`; the backups of worlds and of replaced mods are in it too.

## Check the downloaded file
Every release has a file `SHA256SUMS.txt` with the checksums of the others. If the checksum of your file is the same as
the one in its line there, the file is the one that was published. Run the command in the folder with the download:

| System | Command |
| --- | --- |
| Windows (PowerShell) | `Get-FileHash Modivi-Setup.exe` or `Get-FileHash Modivi.exe` |
| macOS | `shasum -a 256 Modivi-macos.dmg` |
| Linux | `sha256sum modivi-linux-x86_64.tar.gz` |

Capital and small letters make no difference. If the checksums differ, delete the file and download it again.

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
  - open `Modivi-macos.dmg` and drag Modivi to the Applications folder next to it. Or unpack `Modivi-macos.zip` and
    move Modivi to Applications. Open it from there;
  - the app is not signed with an Apple Developer ID and not notarized by Apple, so macOS stops it the first time it
    is opened. How to open it depends on the version of macOS:
    - **macOS 15 Sequoia and later:** Control-click → **Open** no longer gets past this check
      ([Apple](https://developer.apple.com/news/?id=saqachfa)). Open Modivi once and close the warning with **Done**.
      Do not click **Move to Trash** (**Move to Bin** in British English): it is the highlighted button, and after it
      you would have to copy the app again. Then, within about an hour, go to **System Settings → Privacy & Security**,
      scroll down to **Security**, click **Open Anyway** next to the message about Modivi and confirm: the warning
      comes back with an **Open** button, and macOS asks for your login password. From then on
      Modivi opens like any other app (Apple:
      [Open a Mac app from an unknown developer](https://support.apple.com/guide/mac-help/mh40616/mac),
      [Safely open apps on your Mac](https://support.apple.com/en-us/102445));
    - **macOS 14 Sonoma and earlier:** in the Finder, Control-click Modivi, choose **Open**, then **Open** again
      ([Apple, macOS 14](https://support.apple.com/guide/mac-help/mh40616/14.0/mac/14.0));
    - **if macOS says that Modivi "is damaged and can't be opened"**, there is no **Open Anyway** for it. Apple
      names a changed or damaged file as the cause, so first [check the download](#check-the-downloaded-file). If the
      checksum is the same, this command removes the mark macOS puts on downloaded files, which is what makes it
      check the app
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
Modivi.exe "D:\Downloads\pack.mrpack"    # take a file in, as if it were dropped into the window
Modivi.exe --mcp                    # started by AI apps: answers them over standard input and output, no window
```

The last one is also what dropping a file onto the icon of `Modivi.exe` and **Open with** do. The file is taken in once the
window is ready, with the same questions as a file dropped into it. If Modivi is already open, a message asks to drag
the file into its window.
