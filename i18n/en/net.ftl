net-link-report = Report a problem

net-link-wiki = Wiki

net-link-donate = Support the author

net-gb = { $gb } GB

net-gb-tenths = { $whole }.{ $tenth } GB

net-installed = Installed: { $files }

net-dep-failed = {" "}(couldn't install something it needs — { $error })
net-from-fabric = { $name } (from the Fabric website)

net-already = Already installed

net-installed-unchecked = Installed: { $name }. The antivirus didn't answer, so this file couldn't be checked.

net-backed-up = Moved to backup: { $name }

net-updated = Updated: { $name }, version { $version }

net-disabled = Turned off: { $name }
net-enabled = Turned on: { $name }

net-restored = Put back as it was: { $n } { $n ->
        [one] file
       *[other] files
    }

net-wrote = Settings written: { $file }

net-loader-updated = { $loader } updated to { $version }

net-launcher-switched = Launcher switched to Minecraft { $mc } ({ $loader } { $version })

net-memory-set = The game can now use up to { $gb } GB of memory

net-failed = something went wrong

net-loader-no-profile = { $loader } did not send the version details

net-loader-by-hand = { $loader } can only be installed with its own installer from the { $loader } site
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Couldn't put { $loader } into this version: its file isn't laid out the way the installer does it, so it's unclear what can be changed there. Nothing in it was changed. The installer from the { $loader } site can add a usual version beside it.

net-no-launcher-profile = the launcher has no profile with version { $version }

net-no-version = Modrinth has no version for { $loader } { $mc }

net-no-version-plain = Modrinth has no version for the game { $mc } without mods

net-no-version-any = Modrinth has no version for the game { $mc }

net-no-files = this version has no files

net-odd-path = strange path

net-suspicious-link = suspicious link: { $url }

net-odd-name = strange file name: { $file }

net-danger = the antivirus found a threat in “{ $file }”, so this mod was not installed

net-github-wait = GitHub asks you to wait a minute: too many searches in a row

net-read-enough = read enough

net-no-ranges = the server does not send the file in parts

net-before-start = before the start of the file

net-no-size = size unknown

net-unreadable = could not be read

net-file-failed = { $name }: { $why }
net-why-offline = the internet went away. "Retry" picks up where it stopped.
net-why-broke = the connection broke three times. "Retry" picks up where it stopped.
net-why-broke-parts = the connection broke three times. “{ queue-parts }” picks up where it stopped.
net-why-down = { $site } isn't answering right now. Try again in a couple of minutes.
net-why-closed = { $site } doesn't let this network in.
net-why-gone = this file isn't on { $site } any more.
net-why-spoilt = the file arrived damaged twice.
net-why-full = there's not enough space on the disk.
net-why-denied = no permission to write to the game folder.
net-why-locked = another program is using the file — most likely the game or the launcher.
net-why-stopped = stopped.
net-say-net = no connection to { $site }. Check the internet.
net-say-down = { $site } isn't answering right now. Try again in a couple of minutes.
net-say-closed = { $site } doesn't let this network in.
net-say-busy = { $site } asks to wait a minute: too many requests in a row.
net-say-old = { $site } no longer answers this version of Modivi. Update Modivi.
net-say-clock = can't be sure this is { $site }: the computer's clock seems to be wrong. It says today is { $year }-{ $month }-{ $day }. Check the date and time.
net-say-swapped = something between Modivi and { $site } is replacing the connection: most often an antivirus, or a school or work network. Try another network.
net-say-gone = { $site } doesn't have this: maybe it was taken down.
net-say-odd = { $site } sent an answer that makes no sense. Try again a little later.

net-install-made = The Minecraft Launcher has a new installation "{ $name }"
net-install-there = The installation "{ $name }" is already in the Minecraft Launcher
net-install-removed = Installation "{ $name }" removed: its folder is in Modivi's backups
net-install-gone = There is no installation "{ $name }" in the Minecraft Launcher
net-install-open = Close the game in the installation "{ $name }" first
net-install-made-in = { $launcher } has a new installation "{ $name }"
net-install-folder = The folder "{ $path }" is taken already: give the installation another name
net-install-unsafe = Modivi won't move the folder "{ $path }" away whole: it isn't the folder of one game. Remove the installation in the Minecraft Launcher itself and sort out the folder yourself

net-settings-stale = The settings in “{ $file }” changed. I left them as they are. Open the settings again.

# Old queued settings write without the original fingerprint.
net-settings-legacy = This old task has no original file version. Reopen settings and repeat the edit.
