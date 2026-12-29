[Русский](../ru/crashes.md) · [Back to README](../../README.md)

# Crashes

Crash reports, launches the loader refused and JVM crashes, with identical ones grouped. For each: the mods whose code
was running, what changed since the last game that did not crash, whether the mod's authors already know the error,
and suggestions with buttons (switch a suspect off, more memory, another version, undo recent changes).

![Crashes: one crash with the mod whose code was running, how to test the idea, and a similar issue from the mod's tracker (an example)](../screenshots/en-crash.webp)

## Crash analysis in detail

- **Sources:**
  - crash reports;
  - the logs of launches the loader refused (unresolved dependencies, mixin failures);
  - JVM crashes (`hs_err_pid*.log`), including those inside the graphics driver and out-of-memory.
- **Grouping:** identical crashes (same error, different numbers) become one card, with how many times and when.
- **Suspects:**
  - mods whose code was running, and mods whose mixins were applied at the failing frame;
  - when the report names only an outer error, such as "An unexpected critical error was encountered", the error behind
    it is taken from the report's own list of mods that failed to load (Forge, NeoForge) or from the game log. The log
    must be of the same launch: it has the report's UUID or file name, or, for a report without a UUID, the report was
    written while that game ran. Warnings in the log do not count. The mod named in that error comes first, the mod
    that was loading comes next;
  - Sodium, Fabric API, Lithium and the like are shown last, because nearly every stack passes through them;
  - a timeline: when the crashes happened and, where the log says so, when the last game without a crash began. A
    mod in the stack has not necessarily caused the crash;
  - each suspect can be switched off for a test (the question names the mods and worlds that need it) and switched
    back on from the same card.
- **What changed since the last game that did not crash:** mods added, removed or updated, and resource packs
  turned on. This comes from the game logs: Fabric lists mods with versions, NeoForge and Forge list mod files.
- **Suggestions with actions:**
  - more memory: changes only `-Xmx` in the launcher profile, capped at half of the RAM and 16 GB;
  - another version of the mod;
  - undo recent changes;
  - run the game on the dedicated GPU.
- **Known issues:**
  - when Crashes opens, Modivi searches the suspect mod's GitHub issues for the same error, where the mod names its
    repository and the error has words or a method name to search by, and shows each issue found with its status and
    last update. Older crashes are searched on request; a launch the loader refused is not searched;
  - only the error words and the mod's method name are sent.
- **While Modivi is open:** a new crash or refused launch appears within a few seconds, without a rescan: every 4 s the
  names, sizes and times of the crash files and `latest.log` are compared, and only the crashes are read again when
  they change. A new crash is announced once; a window in the background asks for attention (on Windows, its taskbar
  button flashes).
- **Fabric refusing to start.** Incompatible mods, missing dependencies and wrong versions are read from the loader's
  own message, several causes of one launch together, with the versions as they were at that launch.
- **Old crashes.** A crash in the game becomes old after a later game in which a world was opened and the game closed
  normally; a launch the loader refused, after a later launch reached the menu or a world.
- **Off the main page.** A crash can be hidden from the main page and the menu's count, for this installation; it
  stays in Crashes and comes back if it happens again. Logs are never changed.
