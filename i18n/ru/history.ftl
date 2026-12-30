# Texts of src/screens/history.rs: «Что менял Modivi» (every change Modivi made: its undo, its copy deleted for
# good) and the question before an undo.

## The window
# Its name. The tile in «Ещё», Ctrl+K and the texts that send the player here take it as { history-title }.
history-title = Что менял Modivi
history-hint = Каждое изменение можно вернуть: старые файлы ждут в копиях.
history-reading = Читаю, что менялось…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Здесь пока нет изменений, которые можно вернуть.
# Over the list. $size: the room all the copies take ("323 МБ").
history-total = Копии занимают { $size }
# A link that opens «Место на диске».
history-free = Освободить место…
    .tip = Откроется «Место на диске»: там можно удалить сразу все копии старше месяца
history-folder = Открыть папку с копиями

## One change in the list
# Under its headline. $when: the date and time ("18 ноября, 11:38"); $ago: how long ago ("12 минут назад").
history-meta = { $when } · { $ago }
# The same with the room its copy takes. $size: "89 МБ".
history-meta-size = { $when } · { $ago } · { $size }
# Under the date, when some of its files are those of another change: the disk keeps them once. $when: that
# change's date and time ("19 ноября, 19:40").
history-shared = общие файлы с записью от { $when } — место они занимают один раз
# A list that opens: the files the change touched. $n: how many. Also in the question before an undo.
history-what-exactly = Что именно: { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }
history-old = старая запись: вернутся убранные файлы, а новые версии останутся — лишнее потом подскажет страница «Моя игра»
# Under an entry an AI app of the player's made (Claude, ChatGPT), not the player.
history-ai = Сделала нейросеть
history-undo = Вернуть как было
# Hover text of the button with a bin.
history-delete-tip = Удалить копию навсегда. Вернуть это изменение будет нельзя.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Удалить копию навсегда: { $what }

## One step of a change, under «Что именно». $file, $old, $new: file names.
history-step-on = включён { $file }
history-step-off = выключен { $file }
history-step-replaced = заменён { $file }
# One file took the place of another.
history-step-swapped = { $old }, вместо него { $new }
history-step-removed = убран { $file }
history-step-added = добавлен { $file }

## A change's headline: what it did
# Files of one kind, all treated alike. $act: what was done to them; $what: which (history-what-files or
# history-what-file).
history-files = { $act ->
        [updated] Обновлено
        [added] Поставлено
        [removed] Убрано
        [off] Выключено
        [on] Включено
       *[changed] Изменено
    }: { $what }
# $world: the world's folder.
history-trim = Обрезка мира «{ $world }»
# $n: how many settings files.
history-settings = Изменены настройки модов: { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }
history-options = Изменены настройки игры
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Изменены { $what }
history-launcher = Изменена установка игры в лаунчере
# A whole world (one from a friend). $act as in history-files; $name: its folder.
history-world = { $act ->
        [added] Добавлен мир «{ $name }»
        [removed] Убран мир «{ $name }»
       *[changed] Мир «{ $name }» возвращён из копии
    }
# Files of several parts of the game. $n: how many files; $parts: the parts (history-part-…, joined).
history-mixed = Изменено { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }: { $parts }
# An undo of a change. $what: what it put back (history-what-…).
history-undone = Возвращено как было: { $what }

## What a change touched, after «Обновлено:» and the like
# $kind: mod, pack, shader or datapack; $n: how many.
history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] мод
            [few] мода
           *[many] модов
        }
        [pack] { $n } { $n ->
            [one] ресурспак
            [few] ресурспака
           *[many] ресурспаков
        }
        [shader] { $n } { $n ->
            [one] шейдер
            [few] шейдера
           *[many] шейдеров
        }
        [plugin] { $n } { $n ->
            [one] плагин
            [few] плагина
           *[many] плагинов
        }
       *[datapack] { $n } { $n ->
            [one] датапак
            [few] датапака
           *[many] датапаков
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] мод
            [few] мода
           *[many] модов
        }
        [pack] { $n } { $n ->
            [one] ресурспак
            [few] ресурспака
           *[many] ресурспаков
        }
        [shader] { $n } { $n ->
            [one] шейдер
            [few] шейдера
           *[many] шейдеров
        }
        [plugin] { $n } { $n ->
            [one] плагин
            [few] плагина
           *[many] плагинов
        }
       *[datapack] { $n } { $n ->
            [one] датапак
            [few] датапака
           *[many] датапаков
        }
    } — { $names }
# One file. $kind as above; $name: its mod's name, or the file's.
history-what-file = { $kind ->
        [mod] мод
        [pack] ресурспак
        [shader] шейдер
        [plugin] плагин
       *[datapack] датапак
    } «{ $name }»
# $n: how many settings files.
history-what-settings = настройки модов: { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }
history-what-options = настройки игры
history-what-launcher = установка игры в лаунчере
# $name: the world's folder.
history-what-world = мир «{ $name }»
# $n: how many files; $parts: the parts of the game (history-part-…, joined).
history-what-mixed = { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }: { $parts }
# The parts of the game, for a change that touched several.
history-part-mods = моды
history-part-packs = ресурспаки
history-part-shaders = шейдеры
history-part-datapacks = датапаки
history-part-plugins = плагины
history-part-worlds = миры
history-part-settings = настройки модов
history-part-options = настройки игры
history-part-launcher = лаунчер
history-part-other = другие файлы

## The question before an undo (the title and the button are windows-undo-title and windows-undo)
# What it undoes. $what: its headline; $ago: how long ago it was made.
history-undo-what = { $what } — { $ago }
history-undo-note = Файлы, которые появились после этого изменения, не удалятся: они тоже лягут в копию, и это можно будет вернуть.

## The question before a change's copy is deleted for good (it opens in «Место на диске»'s window)
# $size: the room it frees ("89 МБ").
history-delete-ask = Удалить копию навсегда — { $size }?
    .text = Сами моды, миры и настройки не изменятся. Но вернуть это изменение будет уже нельзя.
# The same, for a change some of whose files another change keeps too. $size: what deleting it frees; $when: the
# other change's date and time.
history-delete-shared = Удалить копию навсегда — освободится { $size }?
    .text = Часть её файлов есть и в записи от { $when }: там они останутся, и ту запись можно будет вернуть. Сами моды, миры и настройки не изменятся, но вернуть это изменение будет уже нельзя.
history-delete-go = { common-delete-forever }

# Under a change that was cut short (Modivi closed or the computer off in the middle of it).
history-unfinished = не закончено: Modivi закрыли посреди изменений. «Вернуть как было» уберёт и то, что успело встать.

## Several changes at once: the ticks over the list (common-bulk-…) and what to do with the ones ticked
# Next to «Выбрать все» while nothing is ticked.
history-bulk-hint = — отметь галочками, чтобы вернуть или удалить копии сразу у нескольких
# $n: how many changes are ticked.
history-bulk-undo = Вернуть как было ({ $n })
    .tip = Вернуть отмеченные изменения по очереди, от новых к старым
history-bulk-delete = Удалить копии ({ $n })
    .tip = Удалить копии отмеченных изменений навсегда. Вернуть эти изменения будет уже нельзя.
# The question before several changes are undone (its button is windows-undo). $n: how many.
history-undo-many = Вернуть как было { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }?
    .note = Они вернутся по очереди, от новых к старым. Если одно не вернётся до конца, остальные я трогать не буду, чтобы не перепутать файлы. Файлы, которые появились после этих изменений, не удалятся: они тоже лягут в копии.
# Each of them as a line in «Ход работы». $what: its headline.
history-undo-task = Вернуть как было: { $what }
# The question before the copies of several changes are deleted for good. $n: how many; $size: the room it frees.
# .shared: some of their files are kept by changes not ticked too.
history-delete-many = Удалить копии { $n } { $n ->
        [one] изменения
       *[other] изменений
    } навсегда — освободится { $size }?
    .text = Сами моды, миры и настройки не изменятся. Но вернуть эти изменения будет уже нельзя.
    .shared = Часть их файлов есть и в других записях: там они останутся, и те записи можно будет вернуть. Сами моды, миры и настройки не изменятся, но вернуть эти изменения будет уже нельзя.

history-newer-change = Позже эти же файлы менялись ещё раз. Если вернуть старую копию отдельно, в игре могут остаться две версии.

history-instance-limit = Запись установки исчезнет из Modrinth App. Повторный возврат восстановит только файлы.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } с { $from } на { $to }
# The game's memory in GB, before and after.
history-said-memory = память игры с { $from } до { $to } ГБ
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = настройки { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = настройки { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = настройки игры — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Дальность симуляции
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Возвращены прежние версии: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Почему: { $why }
