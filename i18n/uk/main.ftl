main-logo-tip = Modivi — від латинського modus vivendi, «спосіб ужитися разом»: щоб моди уживалися один з одним

main-help-tip = Як користуватися програмою: коротке навчання

main-lang-tip = Мова вікна

main-tagline = лад у модах і світах Minecraft

main-game = Гра
    .none = Не знайдено
    .tip = Інсталяція, моди якої перевіряє Modivi. Зазвичай та, у яку ти грав останньою.
    .tip-others = Яку інсталяцію перевіряти: з лаунчера Minecraft чи з іншого лаунчера.

main-game-instance = { $name } ({ $launcher })

main-play = Грати
    .open = Гру відкрито

main-play-running = Гра вже відкрита

main-play-lost = Відкрию { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }. Але поки не грай у { $place }: там грали з «{ $name }», а зараз його немає — усе з нього там зникне. Як це виправити — на сторінці «Моя гра».

main-play-errors = Відкрию { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }. Але спочатку виправ { $n } { $n ->
        [one] помилку
        [few] помилки
       *[many] помилок
    } на сторінці «Моя гра» — через { $n ->
        [1] неї
       *[other] них
    } гра може не запуститися.

main-play-ready = { $launcher ->
        [prism] Відкрию Prism Launcher — там запусти «{ $game }»
        [modrinth] Відкрию Modrinth App — там запусти «{ $game }»
        [curseforge] Відкрию CurseForge App — там запусти «{ $game }»
        [atlauncher] Відкрию ATLauncher — там запусти «{ $game }»
       *[official] Відкрию лаунчер Minecraft — там натисни «Грати»
    }

main-launcher-opening = Відкриваю { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }…

main-launcher-failed = Не вдалося відкрити { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] лаунчер Minecraft
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Лаунчер Minecraft
    } не знайдено на цьому комп’ютері. Відкрий його сам.

main-refresh = Перевірити знову
    .tip = Ще раз переглянути файли та оновлення

main-checked = { $n ->
        [0] Перевіряти поки нічого
        [one] Перевірено { $n } файл за { $whole },{ $tenths } с
        [few] Перевірено { $n } файли за { $whole },{ $tenths } с
       *[many] Перевірено { $n } файлів за { $whole },{ $tenths } с
    }

main-offline = Немає зв’язку з Modrinth — оновлення не перевірено
main-offline-down = Modrinth зараз не працює — оновлення не перевірено
main-offline-closed = Modrinth не пускає з цієї мережі — оновлення не перевірено
main-offline-busy = Modrinth просить зачекати хвилину — оновлення не перевірено
main-offline-old = Modrinth більше не відповідає цій версії Modivi — онови Modivi
main-offline-clock = Схоже, годинник комп’ютера показує не той час — оновлення не перевірено
main-offline-swapped = З’єднання з Modrinth щось перехоплює (антивірус, шкільна або робоча мережа) — оновлення не перевірено
main-offline-remembered = Моди показано так, як їх знав Modrinth { $ago }.

main-nav-home = Моя гра

main-nav-build = Мої моди

main-nav-more = Ще

main-nav-crashes = Виліти

main-nav-catalog = Знайти нове

main-running = Гра зараз відкрита
    .text = Можна ставити й оновлювати: усе стане на місце, коли закриєш гру.

main-loading = Дивлюся, що в тебе встановлено…

main-loader = Оновити { $loader } до { $version }?
    .ok = Оновити
    .note = Зроблю те саме, що й встановлювач { $name }: додам нову версію й переключу на неї твою інсталяцію в лаунчері. Моди залишаться на місці.
    .note-own = Заміню у файлі цієї версії тільки частини { $name }, решта в ньому залишиться як була. Новий завантажувач отримають усі інсталяції, які її запускають. Моди залишаться на місці.

main-memory = Дати грі { $gb } ГБ пам’яті?
    .ok = Дати
    .note = Зміню в твоїй інсталяції в лаунчері Minecraft тільки пам’ять (у полі «[Аргументи JVM](term-jvm-args)» — число після -Xmx). Решта залишиться як було.

main-close-launcher = Закрий лаунчер Minecraft перед цим, інакше він може перезаписати свої налаштування. Повернути все можна у вікні «{ history-title }».

main-update-files = { $kind ->
        [mods] Оновити { $n } { $n ->
            [one] мод
            [few] моди
           *[many] модів
        }?
        [packs] Оновити { $n } { $n ->
            [one] пакет ресурсів
            [few] пакети ресурсів
           *[many] пакетів ресурсів
        }?
        [shaders] Оновити { $n } { $n ->
            [one] шейдер
            [few] шейдери
           *[many] шейдерів
        }?
        [datapacks] Оновити { $n } { $n ->
            [one] пакет даних
            [few] пакети даних
           *[many] пакетів даних
        }?
       *[files] Оновити { $n } { $n ->
            [one] файл
            [few] файли
           *[many] файлів
        }?
    }
    .ok = Оновити
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Перед заміною Modivi перевірить завантажений файл і ввімкнені моди. Якщо виникне конфлікт або перевірку не вдасться завершити, мод залишиться без змін.
main-back-files = { $n ->
        [1] Повернути стару версію?
       *[other] Повернути старі версії { $n } { $n ->
            [one] файлу
           *[other] файлів
        }?
    }
    .ok = Повернути

main-remove-files = Прибрати { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }?
    .ok = Прибрати

main-remove-some = Прибрати вибране ({ $n })?

main-off-files = Вимкнути { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }?
    .ok = Усе одно вимкнути

main-needed-by = Від «{ $name }» залежать: { $users }. Без нього вони перестануть працювати.

main-worlds-risk = У { $place } грали з «{ $name }». Якщо зайти туди без нього, усе, що з нього там є (будівлі, речі, істоти), зникне назавжди. Поки не заходиш — нічого не втрачено: мод можна повернути.

main-update-line = { $name }: з { $from } до { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = Зробити { $n } { $n ->
        [one] зміну
        [few] зміни
       *[many] змін
    }?
    .ok = Зробити
main-group-off = Modivi не виправить сам — можна вимкнути
main-changes-left = { $n ->
        [one] Ще { $n } проблема без кнопки: що робити, написано в самій проблемі на сторінці «{ main-nav-home }».
        [few] Ще { $n } проблеми без кнопки: що робити, написано в кожній на сторінці «{ main-nav-home }».
       *[many] Ще { $n } проблем без кнопки: що робити, написано в кожній на сторінці «{ main-nav-home }».
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Прибрати «{ $name }» ({ $file })
main-change-off = Вимкнути «{ $name }»
main-change-on = Увімкнути «{ $name }»
# $to: the new version (may end with a mark like " (бета)").
main-change-update = Оновити «{ $name }» до { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Змінити файл налаштувань { $file }
main-change-other = Інше виправлення

main-switch-stopped = Модів не чіпали: лаунчер залишився на попередній версії гри

main-failed-error = Не вдалося: { $error }

main-check-head = { $folder } · { $game } · { $ms } мс

main-check-counts = моди { $mods }, бібліотеки { $libraries }, пакети ресурсів { $packs }, шейдери { $shaders }, пакети даних { $datapacks }, на Modrinth { $known }

main-check-offline = Modrinth недоступний: { $error }

main-check-error = ПОМИЛКА

main-check-warning = УВАГА

main-check-info = ІНФО

main-check-update = ОНОВИТИ

main-check-crash = ВИЛІТ

main-check-page = Сторінка мода: { $url }
main-check-site = Сайт { $loader }: { $url }

main-check-not-in-all = не входить в «Оновити все»

main-check-came-back = уже зникав і повертався

main-check-quiet = не повторювався: спокійних ігор після нього — { $n }

main-check-suspects = підозрювані: { $names }

main-check-changed = змінилося з гри { $game }: { $list }

main-check-unchanged = змінилося з гри { $game }: нічого

main-check-button = кнопка

main-task-install = Встановити { $name }
main-task-installs = Встановити { $n } { $n ->
    [one] мод
    [few] моди
   *[many] модів
}
main-task-updates = Оновити { $n } { $n ->
    [one] мод
    [few] моди
   *[many] модів
}
main-task-undo = Повернути як було
main-task-changes = { $n } { $n ->
    [one] зміна
    [few] зміни
   *[many] змін
}
main-why-version = Це було для гри { $was }, а тепер стоїть { $now }. Зазирни до списку модів: там будуть оновлення для нової версії.

main-play-after = Спершу встановлю те, що в черзі, а потім сам відкрию лаунчер.
main-play-after-set = Гра відкриється сама, коли все встане. Натисни ще раз — не відкрию.
main-game-named = Інсталяція: { $game }
main-why-needed = «{ $name }» тепер потрібен для: { $users }. Якщо все одно хочеш його прибрати, натисни «Прибрати» у списку модів ще раз.

main-task-new-install = Створити інсталяцію «{ $name }»

main-why-copies-before = Світ перед цим не скопіювався, тому далі нічого не змінено.
main-why-undo-before = Зміну перед цією не вдалося скасувати до кінця, тож решту я не чіпаю — інакше переплутаються файли. Не скасовано: { $n } { $n ->
        [one] зміна
        [few] зміни
       *[many] змін
    }. Їх можна скасувати ще раз у вікні «{ history-title }».

main-task-key = Змінити клавішу

main-task-distance = Змінити дальність промальовування та симуляції

main-task-move = Перехід на Minecraft { $mc }
main-task-copy-world = Копія світу «{ $name }»
main-task-world-back = Світ «{ $name }» із копії
main-worlds-stopped = Світів із копій не повертав: спершу треба повернути все інше
