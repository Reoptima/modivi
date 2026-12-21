# Texts of src/share.rs: sharing a pack of mods, and putting in someone's pack.

## Saving a pack (an .mrpack file in "Downloads")
# The file's name, without ".mrpack": no / \ : * ? " < > | in it. $mc: the game version; $time: date and time.
share-pack-file = Сборка модов { $mc } { $time }
# The pack's name inside the file: whoever opens it sees this.
share-pack-name = Сборка модов { $mc }
share-pack-summary = Сделано в Modivi

## Mods for a server: a folder in "Downloads" with a note in it
# The folder's name: no / \ : * ? " < > | in it. $mc: the game version; $time: date and time.
share-server-folder = Моды для сервера { $mc } { $time }
# The note's file name, without ".txt".
share-server-readme = ПРОЧТИ
# The note, a line each.
share-server-title = Моды для сервера Minecraft { $mc }
share-server-put = Положи все .jar из этой папки в папку mods на сервере.
# $loader: the mod loader ("Fabric"); $version: its version.
share-server-loader = Серверу нужен { $loader } { $version } для Minecraft { $mc }.
# The same without a mod loader.
share-server-no-loader = Серверу нужен Minecraft { $mc }.
# $n: how many mods were copied.
share-server-taken = Взято: { $n }.
# Over a list of mods. $n: how many.
share-server-left = Не взяты — они нужны только в самой игре, серверу не нужны ({ $n }):
share-server-unsure = Взяты на всякий случай — про них нет данных на Modrinth ({ $n }):

## A list of mods to paste into a chat
# $game: the game version and loader.
share-list-title = Мои моды для Minecraft { $game }
# Over each list. $n: how many.
share-list-mods = Моды ({ $n }):
share-list-packs = Ресурспаки ({ $n }):
share-list-shaders = Шейдеры ({ $n }):

## Putting in someone's pack
# What went wrong: shown after "Не получилось открыть сборку: ", so a small letter first.
share-no-index = в файле нет списка модов — это не сборка Modrinth (.mrpack)
# A pack without a name.
share-no-name = без названия
# Warnings. $theirs: the pack's game version or mod loader; $mine: the player's.
share-other-game = Сборка сделана для Minecraft { $theirs }, а у тебя выбрана версия { $mine }.
share-other-loader = В сборке моды для { $theirs }, а у тебя { $mine }.
share-offline = Нет связи с Modrinth: сверить файлы сейчас не с чем, и версии модов из сборки не узнать. Где не ясно, что новее, — решай сам.
# The same over Wi-Fi: the files come from the other computer, and nothing can check them against Modrinth now. Ticked are only
# those that Modrinth knew on that computer.
share-lan-offline = Нет связи с Modrinth. Сейчас я не могу сверить файлы с другого компьютера. Проверь, что отмечено.
# Over the list, when mods Modrinth does not know are in it (unticked, in share-group-strange).
share-strange = Мод — это программа. Моды без галочки не с Modrinth: Modrinth таких файлов не знает, и проверить их не с чем. Отметь их, если доверяешь тому, от кого они.
# The same without the internet: nothing to check them against just now.
share-strange-offline = Мод — это программа. Моды без галочки проверить сейчас не с чем: нет связи с Modrinth. Отметь их, если доверяешь тому, от кого они.
# Notes. $n: how many files.
share-have = Уже есть у тебя, точно такие же: { $n }.
share-foreign = Пропущу файлов не с Modrinth: { $n }.
share-other-files = Настройки и прочие файлы из сборки ({ $n }) не трогаю — только моды, ресурспаки и шейдеры.
# One mod in a list. $name: the mod; $ours: the player's version; $theirs: the pack's.
share-kept-newer = { $name }: у тебя { $ours } — новее, чем в сборке ({ $theirs })
share-update-line = { $name }: с { $ours } до { $theirs }
share-unsure-line = { $name }: у тебя { $ours }, в сборке { $theirs }
# The same for a mod whose newer version nobody can tell. $ours: the player's; $theirs: the pack's.
share-ver-unsure = у тебя { $ours }, в сборке { $theirs }
## Titles of the groups of mods to tick
share-group-get = Нет у тебя — скачать
share-group-take = Нет у тебя — взять из файла сборки
share-group-newer = В сборке новее — обновить
share-group-unsure = Не знаю, что новее — заменить на версию из сборки?
# Files that come from another computer over Wi-Fi.
share-group-friend = Нет у тебя — взять по Wi-Fi
share-group-friend-unknown = Нет у тебя — взять по Wi-Fi (Modrinth такие файлы не знает)
# Mods Modrinth does not know, from a pack's file or over Wi-Fi, missing or newer: they come unticked.
share-group-strange = Моды не с Modrinth — поставить, если доверяешь

## Putting in a pack from a picture
# What went wrong: shown after "Не получилось открыть сборку: ", so a small letter first.
share-picture-none = на этой картинке нет сборки Modivi
share-picture-newer = эту картинку сделала более новая версия Modivi — обнови программу
# A note. $n: how many files.
share-picture-gone = Пропущу файлов, которых больше нет на Modrinth: { $n }.

## Putting in a world with its mods
# The group of the world in the list of ticks.
share-group-world = Мир — в «Одиночную игру»
# $world: its name; $size: how big ("1.2 ГБ").
share-world-line = «{ $world }» ({ $size })
# A world of that name is there already, so this one gets another. $name: the new name.
share-world-line-renamed = «{ $world }» ({ $size }). У тебя уже есть мир с таким именем, поэтому этот будет называться «{ $name }».
# A note: programs (.exe, .bat, .jar…) inside a world are left out. $world: its name; $n: how many.
share-world-programs = Пропущу { $n } { $n ->
    [one] программу
    [few] программы
   *[many] программ
} из мира «{ $world }»: миру { $n ->
    [1] она не нужна
   *[other] они не нужны
}.

# A pack's settings files (config and such), for an installation of its own: their group, line, and the log line after.
share-group-settings = Настройки сборки
share-settings-line = Настройки модов и игры из сборки: { $n } { $n ->
    [one] файл
    [few] файла
   *[many] файлов
}
share-settings-put = Настройки из сборки на месте: { $n } { $n ->
    [one] файл
    [few] файла
   *[many] файлов
}
