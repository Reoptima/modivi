# Texts of src/scan.rs: what the game folder holds, and the problems found in it.

## A launcher version in the version list. $mc: the game version ("26.3").
# A version without a mod loader.
scan-profile-plain = { $mc } — без модов
# $loader: Fabric, Quilt, Forge or NeoForge; $version: the loader's version.
scan-profile = { $mc } — { $loader } { $version }
# The game without a mod loader, where a loader's name would be: "сделан для Fabric, а у тебя игра без модов".
scan-loader-none = игра без модов

## What is wrong with a file inside (shown after the file's name, after a colon or in brackets)
scan-file-not-pack = это не пак
scan-file-broken = файл повреждён
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Не удалось прочитать { $file }. Повтори проверку чуть позже.
scan-unread-short = Файл пока не удалось прочитать
scan-file-not-resourcepack = это не ресурспак (может, это архив, внутри которого лежат паки)
scan-file-not-shader = это не шейдер
scan-file-not-datapack = это не датапак
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = это плагин для серверов Paper и Spigot, а не мод

## The game's folders, by what they are for (shown in quotes: В папке «моды»)
scan-folder-mods = моды
scan-folder-packs = ресурспаки
scan-folder-shaders = шейдеры
scan-folder-datapacks = датапаки
scan-folder-plugins = плагины
# The datapacks folder of one world. $world: the world's name.
scan-folder-world = датапаки мира «{ $world }»

## Buttons next to a problem that fix it (short)
scan-fix-remove = Убрать
scan-fix-remove-old = Убрать старую
# $name: the mod to take out.
scan-fix-remove-name = Убрать «{ $name }»
# $name: the mod, pack or shader to update.
scan-fix-update = Обновить «{ $name }»
# $loader: Fabric Loader or Quilt Loader; $version: its new version.
scan-fix-loader = Обновить { $loader } до { $version }
# $name: the mod to download from Modrinth.
scan-fix-download = Скачать «{ $name }»
# $version: another version of the mod, to put in instead of the one Modrinth took down.
scan-fix-replace = Заменить на { $version }
# $name: a switched-off mod.
scan-library-off = Для работы модов нужен «{ $name }». Сейчас он выключен.
scan-library-choice = Не удалось выбрать мод для «{ $mod }». Проверь выключенные моды в списке.
scan-enable-changed = Не удалось включить мод. Проверь игру и файлы ещё раз.
scan-fix-enable = Включить «{ $name }»
# A problem Modivi cannot mend: its button switches the mod off. $name: the mod.
scan-fix-off = Выключить «{ $name }»
# Beside a resource pack made for another game version that is on.
scan-fix-keep-on = Оставить включённым
# A broken settings file: put back its last good copy, or let the mod write it anew.
scan-fix-config-back = Вернуть как было
scan-fix-config-reset = Сбросить настройки

## Problems and notes in the list of problems
# $loader: Fabric Loader, Quilt Loader, NeoForge or Forge; $version: its new version; $have: the one installed.
scan-loader-new = Вышел новый { $loader } { $version } (у тебя { $have }). Обновлять не обязательно, но некоторые новые моды его требуют.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Вышел новый { $loader } { $version } (у тебя { $have }). Похоже, эту версию игры настраивали вручную. Modivi её не меняет, чтобы не пропали её добавки: установщик с сайта поставит новую рядом, уже без них. Обновлять не обязательно, но некоторые новые моды его требуют.
# The same, for a game of another launcher, which puts the loader in itself. $launcher: Prism Launcher or Modrinth
# App (names: they stay as they are). "Сборка" is what such a launcher plays (an instance).
scan-loader-new-other = Вышел новый { $loader } { $version } (у тебя { $have }). Его ставит { $launcher }: обновить можно в настройках установки. Обновлять не обязательно, но некоторые новые моды его требуют.
# The same, for a server's folder («Свой сервер»): the loader comes from its installer for servers.
scan-loader-new-server = Вышел новый { $loader } { $version } (у сервера { $have }). Обновить его можно тем же установщиком, которым ставили сервер. Обновлять не обязательно, но некоторые новые моды его требуют.
# A file the game does not read in that folder. $folder: one of the folder names above; $file: the file.
scan-stray = В папке «{ $folder }» лежит «{ $file }» — игра такие файлы не видит. Скорее всего, он там лишний.
# Jars in a folder inside the mods folder, which the game does not look into. $folder: that folder; $mods: the mods folder's name (scan-folder-mods); $n: how many jars.
scan-nested = В папке «{ $folder }» внутри «{ $mods }» { $n ->
        [one] лежит { $n } мод
        [few] лежат { $n } мода
       *[many] лежат { $n } модов
    } — игра не берёт моды из папок внутри «{ $mods }».
# A mod's settings file cannot be read. $name: the mod; $file: the file in the config folder; $line: where.
scan-config-broken = Сломались настройки «{ $name }» (файл «{ $file }», строка { $line }). Из-за этого игра может не запуститься.
# The same, for a file no mod is known for.
scan-config-broken-file = Сломался файл настроек «{ $file }» (строка { $line }). Из-за этого игра может не запуститься.
scan-twice = «{ $name }» установлен два раза. Игра возьмёт только одну копию — старую лучше убрать.
# $file: the file in the mods folder.
scan-not-a-mod = «{ $file }» не похож на мод — игра его не загрузит.
# The same, with what is wrong inside. $why: one of the file problems above, or the system's reason.
scan-not-a-mod-why = «{ $file }» не похож на мод — игра его не загрузит ({ $why }).
# $wants: the loaders the mod is made for ("Fabric / Quilt"); $have: the player's loader.
scan-wrong-loader = «{ $name }» сделан для { $wants }. В выбранной версии игры с { $have } он не заработает.
# Multiple loaders and no reliable last launch.
scan-choose-game = Выбери версию игры вверху окна, чтобы проверить моды. Не удалось узнать, какую версию запускали последней.
scan-server-only = «{ $name }» нужен только для серверов — в обычной игре он ничего не делает.
# On a server's folder («Свой сервер»): a mod only for the game.
scan-client-only = «{ $name }» — клиентский мод: на сервере он лишний и может помешать серверу запуститься.
# The same where the server's loader leaves such a mod out by itself: a calm note.
scan-client-skipped = «{ $name }» — клиентский мод: сервер его не загружает. Он не мешает, но здесь лишний, можно убрать.
# A mod needs another mod that is not there. $mod: its title, or its id if Modrinth did not tell; $count: how many version rules there are
# (0: any version will do); $rule: the rules, joined ("1.2 или 1.3"); $search: "failed" when Modrinth was asked
# and did not find it.
scan-dep-missing = Для «{ $name }» нужен ещё один мод — «{ $mod }»{ $count ->
        [0] {""}
       *[other] {" "}(версии { $rule })
    }, а его нет.{ $search ->
        [failed] {" "}Найти его на Modrinth не получилось — поищи по названию.
        [unfit] {" "}Подходящей версии для твоей игры на Modrinth нет.
       *[other] {""}
    }
# $rule: the game versions the mod wants; $have: the player's game version.
scan-wrong-game = «{ $name }» сделан для другой версии игры (нужна { $rule }, у тебя { $have }).
# $dep: the needed mod (or Fabric Loader, Java...); $rule: the versions wanted; $have: the version there.
# $installer: "yes" when it is not a mod but something set up by its own installer (Fabric Loader, Forge).
scan-dep-version = Для «{ $name }» нужна другая версия «{ $dep }»: нужна { $rule }, а стоит { $have }.{ $installer ->
        [yes] {" "}Обнови { $dep } через его установщик.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = «{ $name }» работает только с другой версией мода «{ $mod }»: ему нужна { $rule }, а остальным модам подходит { $other }. Вместе с ними он не запустится.
# $name can do without $dep, but Forge and NeoForge do not start the game with a version of it that $name does not take.
# $rule: the versions it takes; $have: the one here.
scan-dep-optional = «{ $name }» работает не с любой версией «{ $dep }»: подойдёт { $rule }, а стоит { $have }. Вместе с такой игра не запустится.
# Between version rules: "1.2 или 1.3".
scan-rule-or = {" "}или{" "}
# Two mods whose authors say they do not work together. $other: the other mod.
scan-breaks = «{ $name }» и «{ $other }» не работают вместе — так пишет автор. Оставь что-то одно.
scan-conflicts = «{ $name }» и «{ $other }» могут плохо работать вместе — так пишет автор.
scan-incompatible = «{ $name }» и «{ $other }» не работают вместе (так указано на Modrinth). Оставь что-то одно.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] «{ $name }» { $version } пользуется частями «{ $other }», которых в версии { $new } нет.
   *[0] «{ $name }» { $version } пользуется частями «{ $other }», которых в версии { $new } нет, и может работать с ошибками.
}
scan-unused-library = «{ $name }» — библиотека для других модов, но сейчас она никому не нужна. Её можно убрать.
# $folder: one of the folder names above; $file: the file; $problem: what is wrong inside (see above).
scan-bad-file = В папке «{ $folder }» лежит «{ $file }»: { $problem }.
# $lo, $hi: the pack formats the pack is made for; $want: the game's format.
scan-datapack-format = Датапак «{ $name }» в мире «{ $world }» сделан для другой версии игры — может не работать (формат { $lo }–{ $hi }, нужен { $want }).
# $state: "on" while the pack is on: the game switches it off as it starts, unless the player lets it stay (the button is scan-fix-keep-on). $told: "no" when its author wrote its versions wrongly.
scan-pack-format = { $state ->
        [on] Игра считает, что ресурспак «{ $name }» сделан для другой её версии, и при запуске выключит его. Можно оставить его включённым, но часть картинок может выглядеть неправильно
       *[off] Ресурспак «{ $name }» сделан для другой версии игры — часть картинок может выглядеть неправильно
    }{ $told ->
        [no] {""}
       *[yes] {" "}(формат { $lo }–{ $hi }, нужен { $want })
    }.
scan-pack-missing = Ресурспак «{ $name }» включён в игре, но его файла нет. При запуске игра сама уберёт его из списка.
scan-project-gone = Мод «{ $name }» целиком пропал с Modrinth, хотя раньше там был. Так бывает, когда в моде находят вирус, — или автор просто удалил его. Лучше убери, пока не узнаешь, в чём дело.
scan-version-gone = Твою версию мода «{ $name }» убрали с Modrinth. Обычно так убирают старые версии, но иногда — версии с вирусами. Лучше поставь другую.
scan-unknown-origin = Не знаю, откуда мод «{ $name }»: на Modrinth такого файла нет. Скачал его сам — с CurseForge, GitHub или сайта автора? Тогда всё в порядке. Не помнишь откуда — лучше убери.
# Worlds that have things of a mod the game would not load now. $place: which worlds, from worlds-place (it comes
# right after "В"); $state: "off" when the mod is there but switched off, "missing" when it is not there.
scan-world-lacking = В { $place } играли с модом «{ $name }», а { $state ->
        [off] сейчас он выключен
       *[missing] сейчас его нет
    }. Если зайти туда без него, всё, что из него там есть, пропадёт навсегда.
# One resource pack covers pictures of another. $pack: the pack on top; $n: how many pictures; $other: the pack under it.
scan-overlap = «{ $pack }» заменяет { $n } { $n ->
        [one] картинку
        [few] картинки
       *[many] картинок
    } из «{ $other }». Это нормально — так паки и работают.

## Moving to another game version: why a mod stays as it is (after the mod's name and a dash)
scan-keep-fits = эта версия подходит и для новой
scan-keep-likely = скорее всего запустится и так
scan-keep-unknown = его нет на Modrinth — проверь на сайте автора
