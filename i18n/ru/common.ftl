# Texts that several files use. Russian is the source language: the other languages translate this.

# A name in quotes, as in a list of names: «Остров».
common-quote = «{ $text }»
# Between the items of a list: "«Остров», «Замок»".
common-list-sep = {", "}

## Buttons several windows have
# Closes a window: every window that has such a button.
common-close = Закрыть
# Closes a question without doing anything (the windows before a change, dropped files, a new key).
common-cancel = Отмена
# Back to where one was: a mod's page, «Ещё», a window's first step. The tour's step back is tour-back.
common-back = Назад
# Stops taking or giving a pack over Wi-Fi, or putting in a world.
common-stop = Остановить
# Pauses the work: in the line of work and «Ход работы», and taking a pack over Wi-Fi. Its other side is «Продолжить».
common-pause = Пауза

# A new section that still changes: a pill by its name on «Ещё» and at the top of its page («Свой сервер»), and beside
# «Загрузка по частям» in «Настройки»;
# .text says what it means, under the pill on the page and for a screen reader on «Ещё».
common-beta = Бета
    .text = Раздел новый: он работает, но ещё меняется, и в нём могут быть ошибки.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Порядок
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Подробнее

## Words several pages say
# The memory in the settings, and the view distance in «Игра тормозит?».
common-memory-unknown = Не получилось узнать, сколько памяти в компьютере.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] «Установить на клиент» («Install client»)
       *[other] «Install client»
    }
common-install-server = { $loader ->
        [NeoForge] «Установить сервер» («Install server»)
       *[other] «Install server»
    }
# A group of mods to tick in the question before getting them, from a friend's server or a friend's pack.
common-group-off = Есть у тебя, но выключены — включить
# Hover text of a button that changes the game's own settings while the game is open (a key, the view distance).
common-close-game-first = Сначала закрой игру: она сама переписывает свои настройки, когда закрывается.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Как в системе
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
# Beside a mod's name in a list of what goes in (an update, a pack's newer version): from which version to which.
common-ver-update = с { $from } до { $to }

## Several rows at once, over a list with ticks (the lists of mods, «Что менял Modivi», a server's plugins)
# Ticks every row shown.
common-bulk-all = Выбрать все
# How many rows are ticked. $n: how many.
common-bulk-picked = Выбрано: { $n }
# Unticks them all.
common-bulk-clear = Снять выбор

# Undo or delete a backup that is no longer there.
common-backup-missing = Копия недоступна. Возможно, её уже удалили или вернули изменения.

# Gallery and mod screenshots.
common-picture = Картинка { $n } из { $total }

# Shared action on two pages.
common-delete-forever = Удалить навсегда

# Shared action on two pages.
common-check-again = Проверить снова
