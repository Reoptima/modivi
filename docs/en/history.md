[Русский](../ru/history.md) · [Back to README](../../README.md)

# Backups and undo

Select an entry in **What Modivi changed** and review its files before restoring. Replaced files, including
`options.txt` and `launcher_profiles.json`, are kept in `.minecraft/modivi/backup/<time>/`. The undo steps are in
`journal.json`. Modivi checks that it can write the journal before starting a regular batch. If a later write fails,
it tries `recovery.json`, then `pending.json` in the same folder. If both usual paths fail, check the entry in history
and the backup folder. A complete disk failure or sudden shutdown can leave the last change unrecorded.

The settings editor records a pending change before replacing the file. At the next start Modivi checks the
result against the expected contents. A completed write can be undone and is skipped when work resumes.
If the disk filled up, free some space and check history before retrying.

The player's files (`options.txt`, the settings of mods and shaders, the launcher's installation list, Prism's records
of mods) are written whole: the new text is saved beside the old file first, then takes its place. If a write is cut
short, the old file stays. The file remains the same one: a symbolic link still leads where it led, permissions are
kept, and a read-only file is not changed, which Modivi says. A file with hard links, such as an `options.txt` shared by
two games, is written in place so that it stays shared; only there can a power cut at the moment of writing leave a part
of the new text. The previous text, when the change is listed in **What Modivi changed**, is in the backup.

Before updating the official launcher’s installation list, Modivi checks it against the version it read.
If it changed, close the launcher, refresh the game information and review the settings before trying again.

An incomplete backup stops the restore. If a file is busy during a restore, the completed steps get their own
history entry. When the file becomes available, retry the remaining steps of the original entry. Older backups
without a journal can restore only the mods, resource packs and shaders still in them. Restoring files does not
recreate a removed installation entry in the Modrinth App database.

- **Permanent deletion** happens only on the Disk space screen, at a copy on a world's Copies tab and at the entries of
  What Modivi changed (those entries' backups only), after a confirmation whose button opens after three seconds. The
  confirmation is always there; the wait can be switched off for each kind of deletion, under its button or in Settings,
  except for the last copy of a world that is no longer in the game.
- **Confirmation first** for:
  - updates (with the changelog);
  - a mod that others depend on;
  - an older version of a mod, or the undo of its installation, when worlds have its blocks or items: the question names
    these worlds and offers to copy them first;
  - several files at once;
  - a loader install, and the first start with mods;
  - the game's memory;
  - installing a pack, a world or what a server needs;
  - a world put back from its copy, and a move to another game version (with copies of the worlds);
  - mod files added from disk;
  - saving mod or shader settings (every changed value is listed).
- **Work goes into a queue.** Buttons stay active while Modivi works: each press (after its question, if it needs
  one) becomes a task, and tasks run one at a time in the order asked. Each task remembers its game, so another game can
  be shown meanwhile. The line above the page says what is downloading and how far, by megabytes; **Details** lists each
  file, what waits and what is done, with **Undo**. Closing Modivi before the work is done asks first; what was not done
  is offered the next time Modivi opens.
  **Details** counts bytes, files and finished actions apart (without a percentage where a size is unknown), and a
  retry after a failure repeats only the actions that failed.
- **Pause.** **Pause** in that line holds the whole queue: the running task stops before its next change (a file half
  downloaded is kept), and no other starts. **Resume** goes on from there: the task's plan is worked out again against the
  game as it is now, the files continue where they stopped, and a world's unfinished copy starts anew. **Cancel the rest** (in Details) keeps what was done; a
  task stopped that way can still be resumed or undone. Closing Modivi while everything is paused asks nothing: the work
  is offered the next time. While paused, **Play** opens the game at once: old versions stay until new ones have come
  whole.
- **Changes to game files wait until the game closes.** A change asked for meanwhile waits in the queue and goes in once the game is
  closed. While playing you can clear Modivi backups, the icon cache, incomplete downloads, older crash reports and archived logs. On Windows the game is a Java program holding its jar or a mod open (a jar
  held for a moment by Modivi's own scan or by an antivirus does not count); on Linux and macOS, a Java program working
  in the game folder or naming it.
- **Copies, not moves.** A mod file added from disk is copied; a world you receive never replaces an existing world.
- **Downloads:** only from `cdn.modrinth.com`, each checked against its SHA-1. A broken download is tried up to three
  times and carries on from where it broke (HTTP `Range`); without a connection Modivi waits and carries on by itself.
  A file still coming waits in `.minecraft/modivi/downloads/`, never in `mods`; the Disk space screen lists the pieces
  left there as unfinished downloads, to free. Paths in packs with `..`, subfolders
  or hidden files are rejected. Three exceptions, each with its own check:
  - files from another computer over Wi-Fi (SHA-1 from the sender's list, and against Modrinth when online);
  - a new Modivi (SHA-256, from this repository's releases only, and only when you press **Update**);
  - Fabric API from `maven.fabricmc.net`, only while Modrinth does not answer (SHA-1 from the `.sha1` file next to
    it).
- **Modivi's own data** stays in `.minecraft/modivi/`: backups, its settings, caches, icons, pins and the last good
  copies of the mods' settings files. For another launcher's instance, its backups and caches stay in `modivi/`
  inside that instance's game folder, and for My server in `modivi/` inside the server's folder. It does not
  write to the registry or anywhere else.
