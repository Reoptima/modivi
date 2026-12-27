pages-remove = Прибрати

pages-switch-on = Увімкнути
    .tip = Увімкнути знову. Файл нікуди не дівся — він просто знову запрацює.

pages-switch-off = Вимкнути
    .tip = Вимкнути, не видаляючи файл. Увімкнути назад можна цим самим перемикачем.

pages-other-versions = Інші версії

pages-update = Оновити{ $tag }

pages-new-version-tip = Нова версія: { $version }

pages-try-off-tip = Вимкну, не видаляючи. Зник виліт — отже, річ у ньому. Увімкнути назад — однією кнопкою.

pages-pill-off = вимкнено

pages-pill-gone = прибрано з Modrinth

pages-pill-unknown = не з Modrinth

pages-opens-in-browser = Відкриється в браузері

pages-tab-mods = Моди

pages-tab-mods-about = Моди додають у гру нове. Натисни на мод — відкриється його сторінка з картинками й описом.

pages-tab-libraries = Бібліотеки

pages-tab-libraries-about = Бібліотеки: самі нічого не додають, але без них не працюють інші моди.

pages-tab-packs = Пакети ресурсів

pages-tab-packs-about = Змінюють картинки й звуки. Увімкнені зараз у грі — із зеленим перемикачем праворуч.

pages-tab-shaders = Шейдери

pages-tab-shaders-about = Роблять гарне світло й тіні (потрібен мод Iris). Увімкненим може бути тільки один.

pages-tab-datapacks = Пакети даних

pages-tab-datapacks-about = Живуть усередині світів — у кожного світу свої. Вмикаються в самій грі (під час створення світу або командою /datapack).

pages-tab-crashes-about = Розбираю звіти про виліти: що зламалося, які моди причетні й що спробувати. Однакові виліти зібрано разом.

pages-tab-upgrade = Нова версія гри

pages-tab-upgrade-about = Збираєшся оновити Minecraft? Перевір заздалегідь, які моди вже вийшли для нової версії, — а коли захочеш, перейди на неї однією кнопкою.

pages-state-errors = Гра може не запуститися

pages-state-errors-text = Знайдено { $n } { $n ->
        [one] проблему
        [few] проблеми
       *[many] проблем
    }. { $how ->
        [all] { $n ->
            [1] Справа від неї є кнопка — вона все виправить.
           *[other] Біля кожної справа є кнопка — вона все виправить.
        }
        [off] Біля кожної справа є кнопка. Що Modivi не може виправити сам, кнопка вимкне: мод залишиться на місці, увімкнути його можна знову.
       *[some] Де справа є кнопка — вона виправить. Що робити з рештою, написано в самій проблемі.
    }

pages-state-crashed = Гра нещодавно вилітала

pages-state-crashed-text = Зазирни в розділ «Виліти»: там розбір — що зламалося, хто причетний і що спробувати.

pages-state-warns = Є що поправити

pages-state-warns-text = { $how ->
        [some] Гра, найімовірніше, запуститься, але дещо краще виправити.
       *[other] Гра, найімовірніше, запуститься, але дещо краще виправити: у кожної проблеми нижче є кнопка.
    }
pages-off-tip = Modivi не може виправити це сам. Мод вимкнеться, а файл залишиться на місці: увімкнути його можна перемикачем у «{ main-nav-build }».
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = Гру не знайдено
pages-state-missing-text = Вибери версію Minecraft у лаунчері й запусти її хоча б один раз.
pages-state-ok = Усе готове до гри

pages-state-ok-text = Гра має запуститися без сюрпризів.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Запуститься звичайний Minecraft: моди залишаться в теці й не працюватимуть.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Пошкоджених файлів немає. Чого бракує модам для Minecraft 1.12 і старіших, Modivi не знає: у самих модах це не завжди написано.

pages-home-play = Грати

pages-home-play-anyway = Усе одно грати

pages-home-fix-all = Виправити все
    .tip = Виправлю все, що можу, крім закріплених модів і змін у черзі.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Виправити

pages-home-crash-look = Розібрати виліт

pages-home-todo = Що зробити

pages-home-crash = Гра вилетіла { $when }
    .text = Розбір уже готовий: що зламалося і що спробувати.
    .button = Розібрати

pages-ups-new = Вийшли нові версії: { $n }
    .text = Перед оновленням перевірю, які з них підійдуть до решти модів.
    .button = Перевірити й оновити
pages-ups-can = { $kind ->
        [mods] Можна оновити { $n } { $n ->
            [one] мод
            [few] моди
           *[many] модів
        }
        [packs] Можна оновити { $n } { $n ->
            [one] пакет ресурсів
            [few] пакети ресурсів
           *[many] пакетів ресурсів
        }
        [shaders] Можна оновити { $n } { $n ->
            [one] шейдер
            [few] шейдери
           *[many] шейдерів
        }
        [datapacks] Можна оновити { $n } { $n ->
            [one] пакет даних
            [few] пакети даних
           *[many] пакетів даних
        }
       *[files] Можна оновити { $n } { $n ->
            [one] файл
            [few] файли
           *[many] файлів
        }
    }
    .text = { $held ->
        [0] Не обов’язково. Перед оновленням покажу, що нового.
        [one] Ще { $held } нова версія поки не підходить до решти модів.
        [few] Ще { $held } нові версії поки не підходять до решти модів.
       *[many] Ще { $held } нових версій поки не підходять до решти модів.
    }
    .button = Оновити { $n }
pages-ups-held = Нові версії поки не підходять: { $n }
    .text = Вони не працюють з іншими твоїми модами. Вийде щось нове — перевірю знову.
    .button = Чому?
    .tip = Покажу, які моди заважають і що можна зробити
pages-ups-look = Подивитися
pages-held = Нова версія поки не підходить
    .tip = Версія { $version } не працює з іншими твоїми модами. Натисни — покажу, чому.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = Вибрано { $n } з { $all } { $all ->
        [one] оновлення
       *[other] оновлень
    }
    .text = Перед оновленням покажу, що нового.
    .button = Оновити вибрані { $n }

pages-home-worlds = Твої світи
    .about = Кожен світ пам’ятає, які моди йому потрібні
    .folder = Тека світу: «{ $folder }»

pages-home-played = Грали { $when }

pages-home-world-open = Редагувати / перевірити
pages-home-world-ok = Усі моди на місці
    .tip = Усі моди, з якими грали в цьому світі, стоять і ввімкнені.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Потрібні моди
    .tip = Не заходь у цей світ без модів: усе, що з них, там зникне. Спершу вибери вгорі версію гри з модами.

pages-home-world-lacking = Бракує модів: { $n }
    .tip = Поки не заходь у цей світ: усе з цих модів там зникне. Потрібні: { $names }. Кнопка, яка це виправить, — вище, у «Що зробити».

pages-home-last = { $what } — { $when }

pages-home-undo = Повернути
    .tip = Повернути як було. Спершу покажу, що саме повернеться.

pages-home-history = Уся історія

pages-build-about = Усе, що стоїть у грі { $game }

pages-build-add = Додати нове
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Мод з файлу…
    .tip = Поставлю твій власний мод з файлу .jar — наприклад, завантаженого із сайту автора. Спершу перевірю його й тільки потім спитаю. Файл можна й перетягнути у вікно.
pages-build-file-pack = Пакет ресурсів з файлу…
    .tip = Поставлю пакет ресурсів з файлу .zip — наприклад, завантаженого із сайту автора. Твій файл залишиться на місці. Файл можна й перетягнути у вікно.
pages-build-file-shader = Шейдер з файлу…
    .tip = Поставлю шейдер з файлу .zip — наприклад, завантаженого із сайту автора. Твій файл залишиться на місці. Файл можна й перетягнути у вікно.

pages-show-updates-n = З оновленнями · { $n }

pages-update-all = Оновити все ({ $n })
    .tip = Оновлю ввімкнені файли на цій вкладці. Спочатку покажу, що нового.

pages-libraries-fold = Бібліотеки · { $n }
    .show = Показати
    .hide = Сховати

pages-notes = Просто до відома: можна не чіпати

pages-notes-hint = Познач те, що хочеш прибрати: можна одразу кілька

pages-notes-unused = Зайві бібліотеки
    .count = { $n } { $n ->
        [one] зайва бібліотека
        [few] зайві бібліотеки
       *[many] зайвих бібліотек
    }
    .why = Вони потрібні іншим модам, але зараз ними ніхто не користується. Їх можна прибрати.

pages-notes-unknown = Моди не з Modrinth
    .count = { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    } не з Modrinth
    .why = Це файли з CurseForge, GitHub чи сайту автора? Тоді все гаразд. Якщо не знаєш, звідки вони, — краще прибери.

pages-notes-old = Давно не оновлювалися
    .count = { $n } давно не { $n ->
        [one] оновлювався
       *[other] оновлювалися
    }
    .why = Поки вони працюють — усе добре. Якщо перестануть, заміну допоможе знайти кнопка «{ care-similar }».

pages-notes-rest = Решта
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] нотатка
            [few] нотатки
           *[many] нотаток
        }
       *[no] і ще { $n }
    }

pages-notes-years = Понад { $years ->
        [1] рік
        [one] { $years } рік
        [few] { $years } роки
       *[other] { $years } років
    } тому

pages-notes-archived = Автори його більше не розвивають

pages-notes-folder = Тека «{ $folder }» усередині теки «{ $mods }»
    .why = У ній { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }: гра не бере моди з вкладених тек

pages-notes-loader = Вийшов { $loader } { $version }
    .why = У тебе { $have }.{ $how ->
        [launcher] {" "}Його ставить { $launcher }: оновити можна в налаштуваннях інсталяції.
        [own] {" "}Схоже, цю версію гри налаштовували вручну, і Modivi її не змінює: встановлювач поставить нову поруч, без її доповнень.
       *[here] {""}
    } Оновлювати не обов’язково, але деякі нові моди його вимагають

pages-notes-format = { $kind ->
        [data] Пакет даних світу «{ $world }» для іншої версії гри: може не працювати. Зараз вимкнено
       *[pack] Для іншої версії гри: частина зображень може виглядати неправильно. Зараз вимкнено
    }

pages-notes-over = Замінює { $n } { $n ->
        [one] картинку
        [few] картинки
       *[many] картинок
    } з «{ $other }». Це нормально — так паки й працюють

pages-notes-server = Потрібен лише для серверів: у звичайній грі нічого не робить
pages-notes-clash = Разом із «{ $other }» може працювати погано: так пише автор одного з них
pages-notes-stray = Лежить у теці «{ $folder }». Грі не потрібен і не заважає
pages-notes-gone = Увімкнено в грі, але його файлу немає. Під час запуску гра сама прибере його зі списку

pages-notes-similar-tip = Відкрию сторінку мода там, де схожі на нього моди

pages-remove-tip = { $n ->
    [1] Файл не видалиться — його можна повернути у вікні «{ history-title }»
   *[other] Файли не видаляться — їх можна повернути у вікні «{ history-title }»
}

pages-issue-mod-page = Сайт мода

pages-issue-mod-page-tip = Відкрию в браузері сайт, указаний у самому файлі мода:
    { $url }

pages-issue-loader-site = Сайт { $loader }

pages-issue-loader-site-tip = Відкрию в браузері сайт { $loader }. Завантаж там встановлювач, запусти його й вибери { $place ->
        [server] { common-install-server }, а потім теку цього сервера. Встановлювач попередить, що вона не порожня: так і має бути
       *[game] { common-install-client }
    }. Моди залишаться на місці.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Відкрию в браузері сайт { $loader }. Завантаж там встановлювач і запусти його: нова версія з’явиться в лаунчері поруч із цією. Моди залишаться на місці.
    { $url }

pages-search-hint = { $tab ->
    [packs] Знайти в пакетах ресурсів ({ $keys })
    [shaders] Знайти в шейдерах ({ $keys })
    [datapacks] Знайти в пакетах даних ({ $keys })
   *[mods] Знайти в модах ({ $keys })
}
pages-found = Показано { $shown } з { $all }
pages-found-layout = Показано { $shown } з { $all }. Схоже, була ввімкнена інша розкладка — шукаю «{ $query }».

pages-show-all = Усі

pages-show-updates = З оновленнями

pages-show-off = Вимкнені

pages-show-unknown = Не з Modrinth

pages-mismatch = Один мод потребує іншої версії Minecraft.
pages-clash = Два моди не працюють разом.
pages-separate = Звичайне оновлення. Проблема з { $name } залишиться.
pages-problems = З проблемами
pages-no-problems = Проблем не знайдено
pages-sort-problems = Спочатку проблеми
pages-review = Розібратися
pages-later = Можна пізніше
pages-sort-name = За назвою

pages-sort-newest = Нові зверху

pages-sort-biggest = Великі зверху
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Як показувати

pages-view-list = Просто списком

pages-view-series = Серії та доповнення

pages-view-authors = За авторами

pages-view-categories = За категоріями

pages-bulk-hint = — познач галочками, щоб увімкнути, вимкнути чи оновити одразу кілька

pages-bulk-update = Оновити ({ $n })

pages-empty-none = { $tab ->
    [packs] Пакетів ресурсів поки немає
    [shaders] Шейдерів поки немає
    [datapacks] Пакетів даних поки немає
   *[mods] Модів поки немає
}
pages-empty-find = { $tab ->
    [packs] Знайти пакети ресурсів
    [shaders] Знайти шейдери
    [datapacks] Знайти пакети даних
   *[mods] Знайти моди
}
pages-empty-found = { $tab ->
    [packs] Серед пакетів ресурсів немає «{ $query }»
    [shaders] Серед шейдерів немає «{ $query }»
    [datapacks] Серед пакетів даних немає «{ $query }»
   *[mods] Серед модів немає «{ $query }»
}
    .text = Перевір, як написано, або пошукай нове на Modrinth.
pages-empty-found-in = { $tab ->
    [packs] Серед пакетів ресурсів «{ $filter }» немає «{ $query }»
    [shaders] Серед шейдерів «{ $filter }» немає «{ $query }»
    [datapacks] Серед пакетів даних «{ $filter }» немає «{ $query }»
   *[mods] Серед модів «{ $filter }» немає «{ $query }»
}
pages-empty-show = { $show ->
    [updates] Оновлень немає — тут усе свіже
    [off] Вимкнених немає — тут усе ввімкнено
   *[unknown] Тут усе є на Modrinth
}
pages-empty-show-all = Показати все
pages-empty-all = { $tab ->
    [packs] Шукати в усіх пакетах ресурсів ({ $n })
    [shaders] Шукати в усіх шейдерах ({ $n })
    [datapacks] Шукати в усіх пакетах даних ({ $n })
   *[mods] Шукати в усіх модах ({ $n })
}
pages-empty-clear = Очистити пошук
pages-empty-catalog = Знайти на Modrinth: «{ $query }»

pages-group-world = Світ «{ $name }»

pages-group-series = Серія «{ $name }»

pages-group-addons = «{ $name }» та доповнення

pages-group-other-authors = Інші автори

pages-group-no-category = Без категорії

pages-group-alone = Самі по собі

pages-row-spare = зайва копія: поруч стоїть { $version } — гра візьме тільки одну
pages-row-not-mod = не схожий на мод — гра його не завантажить
pages-row-not-mod-why = не схожий на мод — гра його не завантажить ({ $why })

pages-row-unused = зараз нікому не потрібен

pages-row-needed = потрібен для: { $names }

pages-row-remove-tip = Приберу в резервну копію — повернути можна у вікні «{ history-title }»
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = Вильотів не було

pages-crashes-none-text = Якщо гра вилетить, тут з’явиться, що зламалося, які моди в цьому замішані й що спробувати.

pages-crashes-calm = Зараз усе спокійно

pages-crashes-calm-text = Останні виліти більше не повторювалися. Нижче — що тоді сталося, про всяк випадок.

pages-crashes-fresh = Гра нещодавно вилітала: { $n } { $n ->
        [one] причина
        [few] причини
       *[many] причин
    }

pages-crashes-fresh-text = Однакові виліти зібрано разом. У кожного: що зламалося, які моди причетні й що спробувати.

pages-crashes-old = Старі виліти — більше не повторювалися ({ $n })
pages-crashes-new = Гра вилетіла. Що зламалося і що спробувати — у розділі «{ main-nav-crashes }».
pages-crashes-new-startup = Гра не запустилася. Чому і що зробити — у розділі «{ main-nav-crashes }».

pages-crash-report = Гра вилетіла{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } рази
       *[many] {" "}{ $n } разів
    }

pages-crash-startup = Гра не запустилася{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } рази
       *[many] {" "}{ $n } разів
    }

pages-crash-driver = Зламався драйвер відеокарти{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } рази
       *[many] {" "}{ $n } разів
    }

pages-crash-memory-out = Комп’ютеру не вистачило пам’яті{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } рази
       *[many] {" "}{ $n } разів
    }

pages-crash-open-log = Відкрити журнал

pages-crash-open-report = Відкрити звіт

pages-crash-open-tip = Відкриється в Блокноті

pages-crash-open-gz-tip = Покажу файл у теці: він стиснутий

pages-crash-where = Де зламалося: { $kind ->
        [block] блок
        [mob] моб
        [item] предмет
       *[picture] зображення
    } «{ $name }»

pages-crash-suspects = Хто причетний

pages-crash-pack = пакет ресурсів: змінює те, на чому зламалася гра, і тоді був увімкнений

pages-crash-pack-off-tip = Вимкну пакет у налаштуваннях гри. Увімкнути назад — однією кнопкою.

pages-crash-calm = Після цього в гру грали ще { $n } { $n ->
        [one] раз
        [few] рази
       *[many] разів
    }, і виліт не повторився.

pages-crash-after = Виліти почалися після змін, зроблених { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}і ще { $rest }
    }. Якщо до них усе працювало — поверни як було.

pages-crash-undo = Повернути як було

pages-crash-changed-since = Після цього вильоту моди вже змінювали ({ $ago }). Зайди в гру й перевір, чи він повторюється.

pages-crash-later = Після цього гра запускалася, але ще не було такої гри, щоб світ відкрився й спокійно закрився. Щойно буде — виліт піде в старі.

pages-crash-came-back = Цей виліт уже зникав, а потім повертався.

pages-crash-details = Подробиці
pages-crash-hide = Прибрати з головної
pages-crash-show = Повернути на головну
pages-crash-started = Після цього гра вже запускалася.

pages-crash-shaders = Шейдери під час вильотів: { $list }

pages-crash-shaders-off = вимкнені

pages-crash-memory = Пам’яті в гри було до { $memory }

pages-crash-mib = МБ

pages-crash-times = Коли: { $list }

pages-changed-none = З останньої гри без вильоту ({ $calm }) моди та пакети ресурсів не змінювалися.

pages-changed-head = Що змінилося з останньої гри без вильоту ({ $calm })

pages-changed-pack-on = Увімкнено пакет ресурсів «{ $name }»

pages-changed-pack-off = Вимкнено пакет ресурсів «{ $name }»

pages-changed-added-mod = Додано мод «{ $name }» { $version }

pages-changed-added-library = Додано бібліотеку «{ $name }» { $version }

pages-changed-removed-mod = Прибрано мод «{ $name }»

pages-changed-removed-library = Прибрано бібліотеку «{ $name }»

pages-changed-version = «{ $name }»: була версія { $then }, стала { $now }

pages-changed-suspect = він теж причетний до вильоту

pages-changed-versions-tip = Можна повернути колишню версію { $version }

pages-changed-more = і ще { $n } { $n ->
        [one] зміна
        [few] зміни
       *[many] змін
    }

pages-tip-memory = Поставити { $gb } ГБ

pages-tip-memory-tip = Зміню пам’ять у твоїй інсталяції в лаунчері. Повернути можна у вікні «{ history-title }».

pages-tip-copy-path = Скопіювати шлях

pages-tip-copied = Скопійовано

pages-tip-graphics = Налаштування графіки

pages-tip-graphics-tip = Відкриються налаштування графіки Windows

pages-tip-versions-tip = Поставити іншу версію цього мода

pages-tip-cleanup-tip = Скільки місця що займає, і видалити старе

pages-why-named = його назвав завантажувач модів

pages-why-owner = { $kind ->
        [block] це його блок
        [mob] це його моб
        [item] це його предмет
        [picture] це його зображення
       *[other] це його річ
    }

pages-why-code = його код працював у момент помилки

pages-why-mixin = убудував свій код у гру там, де вона зламалася

pages-why-engine = через нього проходять майже всі помилки — сам він винен рідко

pages-why-gone = зараз не встановлений

pages-why-updated = відтоді оновлений: був { $then }, став { $now }

pages-authors-looking = Шукаю, чи знають автори мода про цю помилку…

pages-authors-search = Пошукати в авторів мода

pages-authors-search-tip = Пошукаю схожі повідомлення про помилки на сторінці мода на GitHub

pages-authors-error = Не вдалося пошукати в авторів: { $error }

pages-authors-none = Схожих повідомлень в авторів мода не знайшлося.

pages-authors-open = Відкрити сторінку помилок мода

pages-authors-open-tip = Там можна розповісти авторам про виліт

pages-authors-known = Автори мода знають про цю помилку

pages-authors-alike = В авторів мода є схоже — можливо, це воно

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] ще не виправлено
        [fixed] позначено виправленим: допоможе нова версія мода
       *[closed] закрито без виправлення
    } · оновлено { $when }

pages-settings-mod-tip = Налаштування цього мода — ті самі, що в ньому самому

pages-settings-shader-tip = Налаштування цього шейдера — ті самі, що в Iris

pages-one-shader = Вибери один шейдер. Одночасно працює лише один.

pages-fix-wait = Виправлення вже в черзі або версії модів закріплено.
