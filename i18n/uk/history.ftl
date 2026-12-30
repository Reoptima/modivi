history-title = Що змінював Modivi
history-hint = Кожну зміну можна скасувати: старі файли чекають у копіях.
history-reading = Читаю, що змінювалося…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Тут поки немає змін, які можна скасувати.

history-total = Копії займають { $size }

history-free = Звільнити місце…
    .tip = Відкриється «Місце на диску»: там можна видалити разом усі копії, старші за місяць
history-folder = Відкрити теку з копіями


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = спільні файли із записом від { $when } — місце вони займають один раз

history-what-exactly = Що саме: { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }
history-old = старий запис: повернуться прибрані файли, а нові версії залишаться — зайве потім підкаже сторінка «Моя гра»
history-ai = Зробила нейромережа
history-undo = Повернути як було

history-delete-tip = Видалити копію назавжди. Скасувати цю зміну вже не можна буде.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Видалити копію назавжди: { $what }


history-step-on = увімкнено { $file }
history-step-off = вимкнено { $file }
history-step-replaced = замінено { $file }

history-step-swapped = { $old }, замість нього { $new }
history-step-removed = прибрано { $file }
history-step-added = додано { $file }



history-files = { $act ->
        [updated] Оновлено
        [added] Встановлено
        [removed] Прибрано
        [off] Вимкнено
        [on] Увімкнено
       *[changed] Змінено
    }: { $what }

history-trim = Обрізання світу «{ $world }»

history-settings = Змінено налаштування модів: { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }
history-options = Змінено налаштування гри
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Змінено { $what }
history-launcher = Змінено інсталяцію гри в лаунчері

history-world = { $act ->
        [added] Додано світ «{ $name }»
        [removed] Прибрано світ «{ $name }»
       *[changed] Світ «{ $name }» повернуто з копії
    }

history-mixed = Змінено { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }: { $parts }

history-undone = Повернуто як було: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] мод
            [few] моди
           *[many] модів
        }
        [pack] { $n } { $n ->
            [one] пакет ресурсів
            [few] пакети ресурсів
           *[many] пакетів ресурсів
        }
        [shader] { $n } { $n ->
            [one] шейдер
            [few] шейдери
           *[many] шейдерів
        }
        [plugin] { $n } { $n ->
            [one] плагін
            [few] плагіни
           *[many] плагінів
        }
       *[datapack] { $n } { $n ->
            [one] пакет даних
            [few] пакети даних
           *[many] пакетів даних
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] мод
            [few] моди
           *[many] модів
        }
        [pack] { $n } { $n ->
            [one] пакет ресурсів
            [few] пакети ресурсів
           *[many] пакетів ресурсів
        }
        [shader] { $n } { $n ->
            [one] шейдер
            [few] шейдери
           *[many] шейдерів
        }
        [plugin] { $n } { $n ->
            [one] плагін
            [few] плагіни
           *[many] плагінів
        }
       *[datapack] { $n } { $n ->
            [one] пакет даних
            [few] пакети даних
           *[many] пакетів даних
        }
    } — { $names }

history-what-file = { $kind ->
        [mod] мод
        [pack] пакет ресурсів
        [shader] шейдер
        [plugin] плагін
       *[datapack] пакет даних
    } «{ $name }»

history-what-settings = налаштування модів: { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }
history-what-options = налаштування гри
history-what-launcher = інсталяція гри в лаунчері

history-what-world = світ «{ $name }»

history-what-mixed = { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }: { $parts }

history-part-mods = моди
history-part-packs = пакети ресурсів
history-part-shaders = шейдери
history-part-datapacks = пакети даних
history-part-plugins = плагіни
history-part-worlds = світи
history-part-settings = налаштування модів
history-part-options = налаштування гри
history-part-launcher = лаунчер
history-part-other = інші файли



history-undo-what = { $what } — { $ago }
history-undo-note = Файли, які з’явилися після цієї зміни, не видаляться: вони теж ляжуть у копію, і це можна буде скасувати.



history-delete-ask = Видалити копію назавжди — { $size }?
    .text = Самі моди, світи й налаштування не зміняться. Але скасувати цю зміну вже не можна буде.
history-delete-shared = Видалити копію назавжди — звільниться { $size }?
    .text = Частина її файлів є й у записі від { $when }: там вони залишаться, і той запис можна буде скасувати. Самі моди, світи й налаштування не зміняться, але скасувати цю зміну вже не можна буде.
history-delete-go = { common-delete-forever }

history-unfinished = не завершено: Modivi закрили посеред змін. «Повернути як було» прибере й те, що встигло встати.

history-bulk-hint = — познач галочками, щоб скасувати кілька змін одразу чи видалити їхні копії

history-bulk-undo = Повернути як було ({ $n })
    .tip = Скасувати позначені зміни по черзі, від нових до старих

history-bulk-delete = Видалити копії ({ $n })
    .tip = Видалити копії позначених змін назавжди. Скасувати ці зміни вже не можна буде.

history-undo-many = Скасувати { $n } { $n ->
        [one] зміну
        [few] зміни
       *[many] змін
    }?
    .note = Вони скасуються по черзі, від нових до старих. Якщо якусь не вдасться скасувати до кінця, решту я не чіпатиму, щоб не переплутати файли. Файли, які з’явилися після цих змін, не видаляться: вони теж ляжуть у копії.

history-undo-task = Повернути як було: { $what }

history-delete-many = Видалити копії { $n } { $n ->
        [one] зміни
       *[other] змін
    } назавжди — звільниться { $size }?
    .text = Самі моди, світи й налаштування не зміняться. Але скасувати ці зміни вже не можна буде.
    .shared = Частина їхніх файлів є й в інших записах: там вони залишаться, і ті записи можна буде скасувати. Самі моди, світи й налаштування не зміняться, але скасувати ці зміни вже не можна буде.

history-newer-change = Деякі файли згодом змінилися ще раз. Якщо повернути лише стару копію, у грі можуть залишитися дві версії.

history-instance-limit = Запис інсталяції зникне з Modrinth App. Повторне повернення відновить лише файли.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } з { $from } на { $to }
# The game's memory in GB, before and after.
history-said-memory = пам’ять гри з { $from } до { $to } ГБ
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = налаштування { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = налаштування { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = налаштування гри — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Дальність симуляції
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Повернуто попередні версії: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Чому: { $why }
