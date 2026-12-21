# Texts of src/changes.rs: switching files on and off, backups, undo, cleaning.

## What went wrong: shown after "Не получилось: " (main-failed-error), so a small letter first
# A file could not be moved or renamed. $file: its name; $error: the system's words.
changes-busy = { $file }: { $error } — может, игра запущена?
# $why: the cause in words (fault-…), after the file's name.
changes-stuck = { $file }: { $why }
# A mod could not be switched on or off: a file of the name it would get is there already. $file: that name.
changes-taken = рядом уже есть { $file } — убери одну из двух копий и попробуй снова
changes-datapack = датапаки включаются в самой игре — при создании мира или командой /datapack
changes-no-packs = в options.txt нет списка ресурспаков — запусти игру хотя бы раз
# A settings file that is there but could not be read (not UTF-8, say); nothing was written. $file: its name; $error: the system's words.
changes-unreadable = { $file } не получается прочитать, поэтому Modivi его не менял: { $error }
changes-copy-differs = копия на другом диске вышла не такой, как папка
