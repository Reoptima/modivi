# Texts of src/main.rs: the side panel, the line above the page, the questions before changes, the log lines,
# and the `--check` output.

## The side panel
main-logo-tip = Modivi — от латинского modus vivendi, «способ ужиться вместе»: чтобы моды уживались друг с другом
# Hover text of the "?" button.
main-help-tip = Как пользоваться программой: короткое обучение
# Hover text of the globe button next to it, which opens the list of languages.
main-lang-tip = Язык окна
# Small line under the logo.
main-tagline = порядок в модах и мирах Minecraft
# The game list on the first page. .none: no game found; .tip: hover text of the list; .tip-others: the same
# when the list also has games of other launchers (Prism Launcher, Modrinth App, CurseForge App, ATLauncher).
main-game = Игра
    .none = Не найдена
    .tip = Установка, моды которой проверяет Modivi. Обычно та, в которую ты играл последней.
    .tip-others = Какую установку проверять: из лаунчера Minecraft или из другого лаунчера.
# Another launcher's game, as the list shows it when chosen. $name: its name in that launcher; $launcher: Prism
# Launcher, Modrinth App, CurseForge App or ATLauncher (names: they stay as they are in every language).
main-game-instance = { $name } ({ $launcher })
# The button that opens the Minecraft launcher, at the bottom of the side menu. .open: while the game is open.
main-play = Играть
    .open = Игра открыта
## Hover texts of that button (and of the big one on the first page). $launcher: which launcher it opens — official
## (the Minecraft Launcher), prism (Prism Launcher), modrinth (Modrinth App), curseforge (CurseForge App) or
## atlauncher (ATLauncher). The launchers' names stay as they are in every language.
main-play-running = Игра уже открыта
# $place: which worlds, as the worlds file gives it ("мире «Остров»"); $name: the mod that is gone.
# «Моя игра» is the name of the first page (main-nav-home).
main-play-lost = Открою { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }. Но пока не заходи в { $place }: там играли с «{ $name }», а сейчас его нет — всё из него там пропадёт. Как это исправить — на странице «Моя игра».
# $n: how many errors.
main-play-errors = Открою { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }. Но сначала исправь { $n } { $n ->
        [one] ошибку
        [few] ошибки
       *[many] ошибок
    } на странице «Моя игра» — из-за { $n ->
        [1] неё
       *[other] них
    } игра может не запуститься.
# $game: the name of the other launcher's game . «Играть» is
# the Minecraft Launcher's own button: use the word it shows in this language.
main-play-ready = { $launcher ->
        [prism] Открою Prism Launcher — там запусти «{ $game }»
        [modrinth] Открою Modrinth App — там запусти «{ $game }»
        [curseforge] Открою CurseForge App — там запусти «{ $game }»
        [atlauncher] Открою ATLauncher — там запусти «{ $game }»
       *[official] Открою лаунчер Minecraft — там нажми «Играть»
    }
## Log lines after pressing it. $launcher: as above.
main-launcher-opening = Открываю { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }…
main-launcher-failed = Не получилось открыть { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }
# The hint of a grey «Играть» when the launcher of the game shown is not on this computer. $launcher: as above.
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Лаунчер Minecraft
    } не найден на этом компьютере. Открой его сам.
# Button: look at the files again. On the first page beside the game and over each list of «Мои моды»; named in an answer (`answers.ftl`).
main-refresh = Проверить снова
    .tip = Заново посмотреть файлы и обновления
# Small line under it. $n: how many files (0: no game yet, or nothing put in it); $whole and $tenths: the seconds it took, as in 0,3 (the sign between them is the language's own).
main-checked = { $n ->
        [0] Проверять пока нечего
        [one] Проверено { $n } файл за { $whole },{ $tenths } с
        [few] Проверено { $n } файла за { $whole },{ $tenths } с
       *[many] Проверено { $n } файлов за { $whole },{ $tenths } с
    }
main-offline = Нет связи с Modrinth — обновления не проверены
main-offline-down = Modrinth сейчас не работает — обновления не проверены
main-offline-closed = Modrinth не пускает из этой сети — обновления не проверены
main-offline-busy = Modrinth просит подождать минуту — обновления не проверены
main-offline-old = Modrinth больше не отвечает этой версии Modivi — обнови Modivi
main-offline-clock = Похоже, часы компьютера показывают не то время — обновления не проверены
main-offline-swapped = Соединение с Modrinth что-то подменяет (антивирус, школьная или рабочая сеть) — обновления не проверены
# The hint over the line above when the list shows what Modrinth said last time. $ago: how long ago (ui-ago-…).
main-offline-remembered = Моды показаны так, как их знал Modrinth { $ago }.

## The menu of the side panel: five rows
# The first page: can one play, what to do, the worlds.
# The same name in Ctrl+K.
main-nav-home = Моя игра
# The mods, resource packs, shaders and datapacks, behind one switch.
# The same name over the page, in Ctrl+K and in the tour.
main-nav-build = Мои моды
# The same name over the page, in Ctrl+K and in the tour.
main-nav-catalog = Найти новое
# The same name over the page, in Ctrl+K and in the tour.
main-nav-crashes = Вылеты
# Everything not needed every day: new game version, sharing, history, cleaning, settings.
# The same name over the page, in Ctrl+K and in the tour.
main-nav-more = Ещё

## The line above the page
# The banner over the page while the game is open (title and text).
main-running = Игра сейчас открыта
    .text = Можно ставить и обновлять: всё встанет, когда закроешь игру.
# Before the first check is ready.
main-loading = Смотрю, что у тебя установлено…

## Questions before changes: the value is the title, .ok its button, .note a line of text in it
# $loader: Fabric Loader or Quilt Loader; $version: its new version. In .note, $name: Fabric or Quilt; .note-own: for a version made by hand.
main-loader = Обновить { $loader } до { $version }?
    .ok = Обновить
    .note = Сделаю то же, что установщик { $name }: добавлю новую версию и переключу на неё твою установку в лаунчере. Моды останутся на месте.
    .note-own = Заменю в файле этой версии только части { $name }, остальное в нём останется как было. Новый загрузчик получат все установки, которые её запускают. Моды останутся на месте.
# $gb: whole gigabytes.
main-memory = Поставить игре { $gb } ГБ памяти?
    .ok = Поставить
    .note = Поменяю в твоей установке в лаунчере Minecraft только память (в «[Аргументах JVM](term-jvm-args)» — число после -Xmx). Остальное останется как было.
# A second line in the two questions above.
main-close-launcher = Закрой лаунчер Minecraft перед этим, иначе он может перезаписать свои настройки. Вернуть всё можно в окне «{ history-title }».
# $n: how many files; $kind: what they all are, or files when the kinds differ.
main-update-files = { $kind ->
        [mods] Обновить { $n } { $n ->
            [one] мод
            [few] мода
           *[many] модов
        }?
        [packs] Обновить { $n } { $n ->
            [one] ресурспак
            [few] ресурспака
           *[many] ресурспаков
        }?
        [shaders] Обновить { $n } { $n ->
            [one] шейдер
            [few] шейдера
           *[many] шейдеров
        }?
        [datapacks] Обновить { $n } { $n ->
            [one] датапак
            [few] датапака
           *[many] датапаков
        }?
       *[files] Обновить { $n } { $n ->
            [one] файл
            [few] файла
           *[many] файлов
        }?
    }
    .ok = Обновить
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Перед заменой Modivi проверит скачанный файл и включённые моды. Если появится конфликт или проверку не удастся закончить, мод останется как есть.
main-back-files = { $n ->
        [1] Вернуть старую версию?
       *[other] Вернуть старые версии { $n } { $n ->
            [one] файла
           *[other] файлов
        }?
    }
    .ok = Вернуть
# Taking files out to the backup. $n: how many files.
main-remove-files = Убрать { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }?
    .ok = Убрать
# The same with a folder among them (its mods go with it). $n: how many are ticked.
main-remove-some = Убрать выбранное ({ $n })?
# Switching off files that other mods need. $n: how many files.
main-off-files = Выключить { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }?
    .ok = Всё равно выключить
# A warning in red. $name: the mod; $users: the mods that need it, joined (and "и ещё 3").
main-needed-by = От «{ $name }» зависят: { $users }. Без него они перестанут работать.
# A warning in red. $name: the mod; $place: which worlds, as the worlds file gives it ("мире «Остров»").
main-worlds-risk = С «{ $name }» играли в { $place }. Если зайти туда без него, всё, что из него там есть (постройки, вещи, существа), пропадёт навсегда. Пока не заходишь — ничего не потеряно: мод можно вернуть.
# One update in a list. $name: the mod; $from and $to: versions ($to may end with a mark like " (бета)").
main-update-line = { $name }: с { $from } до { $to }
# Several kinds of change at once («Исправить всё»): each one is a ticked line under it. $n: how many changes.
main-changes = Сделать { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }?
    .ok = Сделать
# In «Исправить всё»: the heading over the mods it can only switch off; they come unticked.
main-group-off = Modivi не исправит сам — можно выключить
# Under it: problems with no button at all. $n: how many.
main-changes-left = Ещё { $n } { $n ->
        [one] проблема
        [few] проблемы
       *[many] проблем
    } без кнопки: что делать, написано { $n ->
        [1] в самой проблеме
       *[other] в каждой
    } на странице «{ main-nav-home }».
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Убрать «{ $name }» ({ $file })
main-change-off = Выключить «{ $name }»
main-change-on = Включить «{ $name }»
# $to: the new version (may end with a mark like " (бета)").
main-change-update = Обновить «{ $name }» до { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Изменить файл настроек { $file }
main-change-other = Другое исправление

## Moving to another game version. $mc: the new game version (such as 1.21.5).
# Log line: the launcher could not be moved to the new version, so the mods were left alone.
main-switch-stopped = Моды не трогал: лаунчер остался на прежней версии игры

## Log lines
# $error: what went wrong, a small letter first.
main-failed-error = Не получилось: { $error }

## `Modivi.exe --check`: the checks as text in the console
# $folder: the game folder; $game: the game version and loader; $ms: milliseconds the check took.
main-check-head = { $folder } · { $game } · { $ms } мс
main-check-counts = моды { $mods }, библиотеки { $libraries }, ресурспаки { $packs }, шейдеры { $shaders }, датапаки { $datapacks }, на Modrinth { $known }
main-check-offline = Modrinth недоступен: { $error }
# Words in the first column, in capitals, at most 8 letters.
main-check-error = ОШИБКА
main-check-warning = ВНИМАНИЕ
main-check-info = ИНФО
main-check-update = ОБНОВИТЬ
main-check-crash = ВЫЛЕТ
# Notes at the end of a line, in brackets.
main-check-page = Страница мода: { $url }
# The site of NeoForge or Forge ($loader), where its installer is.
main-check-site = Сайт { $loader }: { $url }
main-check-not-in-all = не входит в «Обновить все»
main-check-came-back = уже пропадал и возвращался
# $n: calm games after the crash.
main-check-quiet = не повторялся: спокойных игр после него { $n }
main-check-suspects = подозреваемые: { $names }
# $game: when the last game without a crash started; $list: the changed mods.
main-check-changed = изменилось с игры { $game }: { $list }
main-check-unchanged = изменилось с игры { $game }: ничего
# An advice has a button in the window.
main-check-button = кнопка

## What a task is called in «Ход работы»
# One mod from the catalog. $name: its name.
main-task-install = Поставить { $name }
main-task-installs = Поставить { $n } { $n ->
    [one] мод
    [few] мода
   *[many] модов
}
main-task-updates = Обновить { $n } { $n ->
    [one] мод
    [few] мода
   *[many] модов
}
main-task-undo = Вернуть как было
main-task-changes = { $n } { $n ->
    [one] изменение
    [few] изменения
   *[many] изменений
}
# A task waiting in the queue whose game moved to another version meanwhile. $was, $now: game versions.
main-why-version = Это было для игры { $was }, а теперь стоит { $now }. Загляни в список модов: там будут обновления для новой версии.

# The hint of «Играть» while the game shown has work in the queue: pressed, the launcher opens by itself once the work is done.
main-play-after = Сначала поставлю то, что в очереди, потом сам открою лаунчер.
# The same once pressed (pressed again: it does not open).
main-play-after-set = Игра откроется сама, когда всё встанет. Нажми ещё раз — не открою.
# The game button's name for a screen reader. $game: the game shown.
main-game-named = Установка: { $game }
# A task whose removals break more by its turn than its question told. $name: the mod; $users: those that need it.
main-why-needed = «{ $name }» теперь нужен для: { $users }. Если всё равно хочешь его убрать, нажми «Убрать» в списке модов ещё раз.

main-task-new-install = Создать установку «{ $name }»

# The same, when the worlds that were to be copied before it were not.
main-why-copies-before = Мир перед этим не скопировался, поэтому дальше я ничего не менял.
# One of several changes undone at once, held for the player: the one before it did not come back whole. $n: how many
# were not put back (it and the ones after it).
main-why-undo-before = Изменение перед этим не вернулось до конца, поэтому остальные я не трогаю — иначе перепутаются файлы. Не возвращено: { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }. Их можно вернуть снова в окне «{ history-title }».

main-task-key = Изменить клавишу

main-task-distance = Изменить дальность прорисовки и симуляции

## Worlds copied and put back. $mc: a game version; $name: the world's name
# What the task is called in «Ход работы».
main-task-move = Переход на Minecraft { $mc }
# Also the row of the copy there.
main-task-copy-world = Копия мира «{ $name }»
main-task-world-back = Мир «{ $name }» из копии
# Log line: the rest of the undo failed, so the worlds stay as they are.
main-worlds-stopped = Миры из копий не возвращал: сначала нужно вернуть всё остальное
