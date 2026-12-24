# Texts of src/ui.rs: small words that other places put into their sentences (sizes, dates, counts).

## After a version's name, for a test version: "1.2 (бета)". Starts with a space.
ui-tag-beta = {" "}(бета)
ui-tag-alpha = {" "}(альфа)

# Keys in shortcuts ("Ctrl+F"), as the keyboards of this language name them. $os: "macos" on a Mac, where the
# window's shortcuts use the Command key, else "windows" or "linux".
ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

# A list of names cut short: "Sodium, Iris, Lithium и ещё 3".
# $names: the first ones, already joined; $rest: how many more are not named.
ui-short-list = { $names } и ещё { $rest }
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, обновления: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Станет доступна через { $n } { $n ->
        [one] секунду
        [few] секунды
       *[many] секунд
    }
# A button that comes on after a wait, while it waits. $ok: its words; $n: the seconds left.
ui-wait-ok = { $ok } ({ $n })
# A button that comes on after a wait, pressed before its time: its tip. $n: the seconds left.
ui-wait-early = Подожди ещё { $n } { $n ->
        [one] секунду
        [few] секунды
       *[many] секунд
    }: кнопка заработает, когда полоска на ней заполнится.
# For a screen reader: the mark of a wait (a square of chunks filling in, or a spinner).
ui-waiting = Подожди немного
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
# The tip of «Назад» on a page: the keys that go back too.
ui-back-keys = Можно и клавишами: Alt + стрелка влево. Или боковой кнопкой мыши «назад».

# Not shown. Every line about a failure starts with these words, so the window can tell such lines from
# the rest: messages about a failure must start with them too.
ui-failed-start = Не получилось

## Categories of mods, as on Modrinth (pills on a mod's page, the filter of the catalog).
ui-category-adventure = Приключения
ui-category-cursed = Необычное
ui-category-decoration = Декор
ui-category-economy = Экономика
ui-category-equipment = Снаряжение
ui-category-food = Еда
ui-category-game-mechanics = Игровые механики
ui-category-library = Библиотеки
ui-category-magic = Магия
ui-category-management = Управление
ui-category-minigame = Мини-игры
ui-category-mobs = Мобы
ui-category-optimization = Оптимизация
ui-category-social = Общение
ui-category-storage = Хранение
ui-category-technology = Технологии
ui-category-transportation = Перемещение
ui-category-utility = Утилиты
ui-category-worldgen = Генерация мира

## Where a mod is needed, after "Где нужен": in the game on the player's computer, and on a server.
ui-sides-both-optional = в игре; на сервере — по желанию
ui-sides-both = и в игре, и на сервере
ui-sides-client = только в игре: [клиентский мод](term-client-mod)
ui-sides-server = только на сервере: [серверный мод](term-server-mod)
# The same two for what is not a mod (a resource pack, a shader, a data pack).
ui-sides-client-plain = только в игре
ui-sides-server-plain = только на сервере

## Big numbers, short (downloads). A number with a fraction comes in two parts: "1,5" is $whole 1 and $tenth 5; the sign between them is the language's own.
ui-count-millions = { $whole },{ $tenth } млн
# $n: thousands.
ui-count-thousands = { $n } тыс.
# Between the thousands of a whole number («10 557»): a space that does not break, a comma or a point.
ui-thousands = {"\u00A0"}

## Sizes of files. A number with a fraction comes in two parts: "2,5" is $whole 2 and $tenth 5; the sign between them is the language's own.
ui-size-gb = { $whole },{ $tenth } ГБ
ui-size-mb = { $n } МБ
ui-size-kb = { $n } КБ

# A day of the year: "1 ноября". $day: the day of the month; $month: the month, 1 to 12.
ui-day = { $day } { $month ->
        [1] января
        [2] февраля
        [3] марта
        [4] апреля
        [5] мая
        [6] июня
        [7] июля
        [8] августа
        [9] сентября
        [10] октября
        [11] ноября
        [12] декабря
       *[other] {""}
    }

## How long ago something happened. $n: how many minutes, hours or days.
ui-ago-now = только что
ui-ago-minutes = { $n } { $n ->
        [one] минуту
        [few] минуты
       *[many] минут
    } назад
ui-ago-hours = { $n } { $n ->
        [one] час
        [few] часа
       *[many] часов
    } назад
ui-ago-days = { $n } { $n ->
        [one] день
        [few] дня
       *[many] дней
    } назад

# How many files: "1 файл", "2 файла", "5 файлов".
ui-files = { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }

# A size under 10 MB, with tenths: «4,8 МБ».
ui-size-mb-tenths = { $whole },{ $tenth } МБ
# A failure (ui::failure): its button that tries again; the fold with the words the network or the system gave, as
# they came; the button that copies them (to search the internet for them).
ui-retry = Повторить
ui-details = Подробности
ui-copy = Скопировать

# Under the main button of a question before deleting that waits: switches the wait off for this kind of deleting (and
# on again, unticked). The question stays.
ui-wait-skip = Больше не ждать
    .tip = Кнопка будет нажиматься сразу, а вопрос останется. Вернуть ожидание можно в «{ setup-title }».
