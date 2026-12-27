# Texts of src/pages.rs: the middle of the window (the home page, problems, the lists, «Ещё», crashes).

## Buttons and words used on several pages
# Takes a file out into the backup (it can be put back).
pages-remove = Убрать
# The same words are the hover texts (.tip) of the switch at the right of each row in a list.
pages-switch-on = Включить
    .tip = Включить снова. Файл никуда не девался — он просто опять заработает.
pages-switch-off = Выключить
    .tip = Выключить, не удаляя файл. Включить обратно — этим же переключателем.
# Opens the list of other versions of a file.
pages-other-versions = Другие версии
# The update button. $tag: " (бета)", " (альфа)" or nothing, with its space in front.
pages-update = Обновить{ $tag }
# Hover text on the update button. $version: the new version.
pages-new-version-tip = Новая версия: { $version }
# Hover text on "Выключить" for a mod or pack that may cause a crash.
pages-try-off-tip = Выключу, не удаляя. Пропал вылет — значит, дело в нём. Включить обратно — одной кнопкой.
# Grey marks on the right of a row.
pages-pill-off = выключен
pages-pill-gone = убран с Modrinth
pages-pill-unknown = не с Modrinth
# Hover text on a link.
pages-opens-in-browser = Откроется в браузере

## The pages' names and the line under each name. The first four are also the parts of the switch on
## «Мои моды» (short: they sit side by side).
pages-tab-mods = Моды
pages-tab-mods-about = Моды добавляют в игру новое. Нажми на мод — откроется его страница с картинками и описанием.
pages-tab-libraries = Библиотеки
# Also the line on the folded block of libraries under the mods.
pages-tab-libraries-about = Библиотеки: сами ничего не добавляют, но без них не работают другие моды.
# The same name in Ctrl+K.
pages-tab-packs = Ресурспаки
pages-tab-packs-about = Меняют картинки и звуки. Включённые сейчас в игре — с зелёным переключателем справа.
# The same name in Ctrl+K.
pages-tab-shaders = Шейдеры
pages-tab-shaders-about = Делают красивый свет и тени (нужен мод Iris). Включённым может быть только один.
# The same name in Ctrl+K.
pages-tab-datapacks = Датапаки
pages-tab-datapacks-about = Живут внутри миров — у каждого мира свои. Включают их в самой игре (при создании мира или командой /datapack).
pages-tab-crashes-about = Разбираю отчёты о вылетах: что сломалось, какие моды замешаны и что попробовать. Одинаковые вылеты собраны вместе.
# The same name on its tile in «Ещё» and in Ctrl+K.
pages-tab-upgrade = Новая версия игры
pages-tab-upgrade-about = Собираешься обновить Minecraft? Проверь заранее, какие моды уже вышли для новой версии, — а когда будешь готов, перейди на неё одной кнопкой.

## The first page: how things are, in one headline and one sentence
pages-state-errors = Игра может не запуститься
# $n: how many problems.
pages-state-errors-text = { $n ->
        [one] Нашлась { $n } проблема
        [few] Нашлись { $n } проблемы
       *[many] Нашлось { $n } проблем
    }. { $how ->
        [all] { $n ->
            [1] Справа от неё есть кнопка — она всё исправит.
           *[other] У каждой справа есть кнопка — она всё исправит.
        }
        [off] Справа есть кнопки. Что Modivi не может исправить сам, кнопка выключит: мод останется на месте, включить его можно обратно.
       *[some] Где справа есть кнопка — она исправит. Что делать с остальными, написано в самой проблеме.
    }
pages-state-crashed = Игра недавно вылетала
pages-state-crashed-text = Загляни во «Вылеты»: там разбор — что сломалось, кто замешан и что попробовать.
pages-state-warns = Есть что поправить
pages-state-warns-text = { $how ->
        [some] Игра скорее всего запустится, но кое-что лучше исправить.
       *[other] Игра скорее всего запустится, но кое-что лучше исправить: у каждой проблемы ниже есть кнопка.
    }
# The hint of such a button (scan-fix-off).
pages-off-tip = Modivi не может исправить это сам. Мод выключится, а файл останется на месте: включить его можно переключателем в «{ main-nav-build }».
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }
pages-state-missing = Игра не найдена
pages-state-missing-text = Выбери версию Minecraft в лаунчере и запусти её хотя бы один раз.
pages-state-ok = Всё готово к игре
pages-state-ok-text = Игра должна запуститься без сюрпризов.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Запустится обычный Minecraft: моды останутся в папке и работать не будут.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Повреждённых файлов нет. Чего не хватает модам для Minecraft 1.12 и более ранних версий, Modivi не знает: в самих модах это не всегда написано.

## The first page («Моя игра»): the buttons next to the headline
# The big green button when nothing is in the way.
pages-home-play = Играть
# A smaller button under the main one, when something should be fixed first.
pages-home-play-anyway = Всё равно играть
# The big green button when there are problems with buttons. .tip: its hover text.
pages-home-fix-all = Исправить всё
    .tip = Исправлю всё, что могу, кроме закреплённых модов и того, что уже в очереди.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Исправить
# The big green button after a crash: opens «Вылеты».
pages-home-crash-look = Разобрать вылет

## The first page: «Что сделать», cards with one button each
pages-home-todo = Что сделать
# A crash, when there are also errors. $when: the date and time ("2 ноября, 19:07").
pages-home-crash = Игра вылетела { $when }
    .text = Разбор уже готов: что сломалось и что попробовать.
    .button = Разобрать
# The card of the updates, before it is known which go in: how many files have a new version.
pages-ups-new = Вышли новые версии: { $n }
    .text = Перед обновлением проверю, какие из них подойдут к остальным модам.
    .button = Проверить и обновить
# The same card once that is known. $n: how many go in; $kind: what they all are, or files when the
# kinds differ; $held: how many more do not go in as things are.
pages-ups-can = { $kind ->
        [mods] Можно обновить { $n } { $n ->
            [one] мод
            [few] мода
           *[many] модов
        }
        [packs] Можно обновить { $n } { $n ->
            [one] ресурспак
            [few] ресурспака
           *[many] ресурспаков
        }
        [shaders] Можно обновить { $n } { $n ->
            [one] шейдер
            [few] шейдера
           *[many] шейдеров
        }
        [datapacks] Можно обновить { $n } { $n ->
            [one] датапак
            [few] датапака
           *[many] датапаков
        }
       *[files] Можно обновить { $n } { $n ->
            [one] файл
            [few] файла
           *[many] файлов
        }
    }
    .text = { $held ->
        [0] Не обязательно. Перед обновлением покажу, что нового.
        [one] Ещё { $held } новая версия пока не подходит к остальным модам.
        [few] Ещё { $held } новые версии пока не подходят к остальным модам.
       *[many] Ещё { $held } новых версий пока не подходят к остальным модам.
    }
    .button = Обновить { $n }
# The same card when none of the $n goes in.
pages-ups-held = Новые версии пока не подходят: { $n }
    .text = Они не работают с другими твоими модами. Выйдет что-то новое — проверю снова.
    .button = Почему?
    .tip = Покажу, какие моды мешают и что можно сделать
# The button of that card on the first page: opens the question of all the updates.
pages-ups-look = Посмотреть
# In a mod's row and on its page, in place of «Обновить»; a click tells why. $version: the new version.
pages-held = Новая версия пока не подходит
    .tip = Версия { $version } не работает с другими твоими модами. Нажми — покажу, почему.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = Выбрано { $n } из { $all } { $all ->
        [one] обновления
       *[other] обновлений
    }
    .text = Перед обновлением покажу, что нового.
    .button = Обновить выбранные { $n }

## The first page: the worlds
# .folder: in a world card's tip, when the world's name in the game differs from its folder's (renamed in the game).
pages-home-worlds = Твои миры
    .about = Каждый мир помнит, какие моды ему нужны
    .folder = Папка мира: «{ $folder }»
# $when: how long ago ("3 дня назад", "только что").
pages-home-played = Играли { $when }
# Over a world's card under the pointer, with a gear: a click opens the world's window (map, trimming, space).
pages-home-world-open = Настроить / проверить
pages-home-world-ok = Все моды на месте
    .tip = Все моды, с которыми играли в этом мире, стоят и включены.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Нужны моды
    .tip = Не заходи в этот мир без модов: всё, что из них, там пропадёт. Сначала выбери наверху версию игры с модами.
# $n: how many mods the world needs that are gone or switched off. .tip: $names, those mods.
pages-home-world-lacking = Не хватает { $n } { $n ->
        [one] мода
       *[other] модов
    }
    .tip = Пока не заходи в этот мир: всё из этих модов там пропадёт. Нужны: { $names }. Кнопка, которая это исправит, — выше, в «Что сделать».

## The first page: the last change
# $what: what was done, as «Что менял Modivi» heads it (history-files, history-launcher… «Обновлено: 6 модов»);
# $when: how long ago («3 дня назад»).
pages-home-last = { $what } — { $when }
pages-home-undo = Вернуть
    .tip = Вернуть как было. Сначала покажу, что именно вернётся.
pages-home-history = Вся история

## «Мои моды»: the mods, resource packs, shaders and datapacks
# $game: the game version, as in the list on the first page ("26.3 — Fabric 0.20.1").
pages-build-about = Всё, что стоит в игре { $game }
# A button that opens «Найти новое».
pages-build-add = Добавить новое
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Мод из файла…
    .tip = Поставлю свой мод из файла .jar — например, скачанный с сайта автора. Сначала проверю его и только потом спрошу. Файл можно и перетащить в окно.
pages-build-file-pack = Ресурспак из файла…
    .tip = Поставлю ресурспак из файла .zip — например, скачанный с сайта автора. Твой файл останется на месте. Файл можно и перетащить в окно.
pages-build-file-shader = Шейдер из файла…
    .tip = Поставлю шейдер из файла .zip — например, скачанный с сайта автора. Твой файл останется на месте. Файл можно и перетащить в окно.
# The update filter with how many can be updated.
pages-show-updates-n = С обновлениями · { $n }
# The big button when only updates are shown. $n: how many.
pages-update-all = Обновить все { $n }
    .tip = Обновлю включённые файлы на этой вкладке. Сначала покажу, что нового.
# The folded block of libraries under the mods. $n: how many. .show/.hide: its button.
pages-libraries-fold = Библиотеки · { $n }
    .show = Показать
    .hide = Спрятать

## The first page: the problems
# The card of notes that need nothing done; its button is pages-libraries-fold.show and .hide.
pages-notes = Просто к сведению: можно не трогать
# Beside «Выбрать все», while nothing is ticked.
pages-notes-hint = Отметь то, что хочешь убрать: можно сразу несколько
# The groups in the card. .count: how many, in the card's grey line, the kinds joined by dots («3 лишние библиотеки · 2 мода не с Modrinth · и ещё 5»); .why: under the group's name.
pages-notes-unused = Лишние библиотеки
    .count = { $n } { $n ->
        [one] лишняя библиотека
        [few] лишние библиотеки
       *[many] лишних библиотек
    }
    .why = Они нужны другим модам, но сейчас ими никто не пользуется. Их можно убрать.
pages-notes-unknown = Моды не с Modrinth
    .count = { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    } не с Modrinth
    .why = Скачал их сам — с CurseForge, GitHub или сайта автора? Тогда всё в порядке. Не помнишь откуда — лучше убери.
pages-notes-old = Давно не обновлялись
    .count = { $n } давно не { $n ->
        [one] обновлялся
       *[other] обновлялись
    }
    .why = Пока они работают — всё хорошо. Если перестанут, замену поможет найти кнопка «{ care-similar }».
# $alone: "yes" when there are no notes of the other kinds.
pages-notes-rest = Остальное
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] заметка
            [few] заметки
           *[many] заметок
        }
       *[no] и ещё { $n }
    }
# The small line under a mod's name in the card: when it last changed ($years: whole years), or what the note is.
pages-notes-years = Больше { $years ->
        [1] года
       *[other] { $years } лет
    } назад
pages-notes-archived = Авторы его больше не развивают
# A folder with mods in the mods folder. $folder: its name; $mods: the mods folder's name (scan-folder-mods); .why: under it, $n: how many mods.
pages-notes-folder = Папка «{ $folder }» внутри папки «{ $mods }»
    .why = В ней { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }: игра не берёт моды из вложенных папок
# $loader: Fabric Loader, NeoForge…; .why: $have: the version now; $how: "launcher" when another launcher ($launcher) puts it in itself, "own" for a version made by hand.
pages-notes-loader = Вышел { $loader } { $version }
    .why = У тебя { $have }.{ $how ->
        [launcher] {" "}Его ставит { $launcher }: обновить можно в настройках установки.
        [own] {" "}Похоже, эту версию игры настраивали вручную, и Modivi её не меняет: установщик поставит новую рядом, без её добавок.
       *[here] {""}
    } Обновлять не обязательно, но некоторые новые моды его требуют
# A pack that is switched off. $kind: "data" for a datapack of the world $world, else "pack".
pages-notes-format = { $kind ->
        [data] Датапак мира «{ $world }» для другой версии игры: может не работать. Сейчас выключен
       *[pack] Для другой версии игры: часть картинок может выглядеть неправильно. Сейчас выключен
    }
# A resource pack above another in the game's list. $n: pictures; $other: the pack under it.
pages-notes-over = Заменяет { $n } { $n ->
        [one] картинку
        [few] картинки
       *[many] картинок
    } из «{ $other }». Это нормально — так паки и работают
pages-notes-server = Нужен только для серверов: в обычной игре ничего не делает
# A mod whose author, or the other mod's ($other), advises against having both; the loader only warns of it.
pages-notes-clash = Вместе с «{ $other }» может работать плохо: так пишет автор одного из них
# A text or a file of the system's own in a folder of the game's ($folder: scan-folder-mods and the like).
pages-notes-stray = Лежит в папке «{ $folder }». Игре не нужен и не мешает
# A resource pack on the game's list whose file is not there.
pages-notes-gone = Включён в игре, но его файла нет. При запуске игра сама уберёт его из списка
# Hover text of «Похожие моды» there: the mod's page opens at its similar mods.
pages-notes-similar-tip = Открою страницу мода там, где похожие на него моды
# Hover text of «Убрать»: nothing is deleted. $n: how many files (one: [1]).
pages-remove-tip = { $n ->
    [1] Файл не удалится — его можно вернуть в окне «{ history-title }»
   *[other] Файлы не удалятся — их можно вернуть в окне «{ history-title }»
}
# A button that opens the mod's site in the browser.
pages-issue-mod-page = Сайт мода
# Hover text on it. $url: the address, on its own line.
pages-issue-mod-page-tip = Открою в браузере сайт, который указан в самом файле мода:
    { $url }
# A button that opens the site of NeoForge or Forge ($loader), whose new version is put in by its own installer.
pages-issue-loader-site = Сайт { $loader }
# Hover text on it. $place: server for a server's folder, else game. $url: the address.
pages-issue-loader-site-tip = Открою в браузере сайт { $loader }. Скачай там установщик, запусти его и выбери { $place ->
        [server] { common-install-server }, а потом папку этого сервера. Установщик предупредит, что она не пустая: так и должно быть
       *[game] { common-install-client }
    }. Моды останутся на месте.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Открою в браузере сайт { $loader }. Скачай там установщик и запусти его: новая версия появится в лаунчере рядом с этой. Моды останутся на месте.
    { $url }

## Above a list: search, what to show, how to group
# The list's search box. $tab: which list (mods, packs, shaders, datapacks); $keys: Ctrl+F, Cmd+F on a Mac.
pages-search-hint = { $tab ->
    [packs] Найти в ресурспаках ({ $keys })
    [shaders] Найти в шейдерах ({ $keys })
    [datapacks] Найти в датапаках ({ $keys })
   *[mods] Найти в модах ({ $keys })
}
# Under the filters while the search box or a filter narrows the list. $shown: rows shown; $all: rows the list has.
pages-found = Показано { $shown } из { $all }
# The same, when the words were typed with the other keyboard layout on. $query: the words looked for instead.
pages-found-layout = Показано { $shown } из { $all }. Похоже, была включена другая раскладка — ищу «{ $query }».
pages-show-all = Все
pages-show-updates = С обновлениями
pages-show-off = Выключенные
pages-show-unknown = Не с Modrinth
pages-mismatch = Один мод требует другую версию Minecraft.
# As pages-mismatch: the only problem is two mods that clash, and its card with its buttons is below.
pages-clash = Два мода не работают вместе.
pages-separate = Обычное обновление, ошибка { $name } останется.
pages-problems = С проблемами
pages-no-problems = Проблем не найдено
pages-sort-problems = Сначала проблемы
pages-review = Разобраться
pages-later = Можно позже
pages-sort-name = По названию
pages-sort-newest = Новые сверху
pages-sort-biggest = Большие сверху
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Как показывать
pages-view-list = Просто списком
pages-view-series = Серии и дополнения
pages-view-authors = По авторам
pages-view-categories = По категориям
# Next to "Выбрать все" while nothing is ticked.
pages-bulk-hint = — отметь галочками, чтобы включить, выключить или обновить сразу несколько
# $n: how many of the ticked ones can be updated.
pages-bulk-update = Обновить ({ $n })

## A list with nothing to show: why, and the ways out. $tab: which list (mods, packs, shaders, datapacks).
# The list has nothing at all.
pages-empty-none = { $tab ->
    [packs] Ресурспаков пока нет
    [shaders] Шейдеров пока нет
    [datapacks] Датапаков пока нет
   *[mods] Модов пока нет
}
# Its button: «Найти новое» for files of this kind.
pages-empty-find = { $tab ->
    [packs] Найти ресурспаки
    [shaders] Найти шейдеры
    [datapacks] Найти датапаки
   *[mods] Найти моды
}
# The search box finds nothing. $query: the words typed. .text: under it, when the whole list has none either.
pages-empty-found = { $tab ->
    [packs] Среди ресурспаков нет «{ $query }»
    [shaders] Среди шейдеров нет «{ $query }»
    [datapacks] Среди датапаков нет «{ $query }»
   *[mods] Среди модов нет «{ $query }»
}
    .text = Проверь, как написано, или поищи новое на Modrinth.
# The same with a filter chosen. $filter: its name, as on its button («С обновлениями»).
pages-empty-found-in = { $tab ->
    [packs] Среди ресурспаков «{ $filter }» нет «{ $query }»
    [shaders] Среди шейдеров «{ $filter }» нет «{ $query }»
    [datapacks] Среди датапаков «{ $filter }» нет «{ $query }»
   *[mods] Среди модов «{ $filter }» нет «{ $query }»
}
# A filter that finds nothing, with nothing typed. $show: the filter (updates, off, unknown).
pages-empty-show = { $show ->
    [updates] Обновлений нет — здесь всё свежее
    [off] Выключенных нет — здесь всё включено
   *[unknown] Здесь всё есть на Modrinth
}
# Its button: the filter back to «Все».
pages-empty-show-all = Показать все
# The same search with the filter «Все». $n: how many it finds there.
pages-empty-all = { $tab ->
    [packs] Искать во всех ресурспаках ({ $n })
    [shaders] Искать во всех шейдерах ({ $n })
    [datapacks] Искать во всех датапаках ({ $n })
   *[mods] Искать во всех модах ({ $n })
}
# Empties the search box.
pages-empty-clear = Очистить поиск
# Opens «Найти новое» looking up the words typed (the catalog is Modrinth's). $query: the words.
pages-empty-catalog = Найти на Modrinth: «{ $query }»

## Groups in a list (headings). $name: a world, a series or a mod.
pages-group-world = Мир «{ $name }»
pages-group-series = Серия «{ $name }»
pages-group-addons = «{ $name }» и дополнения
pages-group-other-authors = Остальные авторы
pages-group-no-category = Без категории
pages-group-alone = Сами по себе

## A row in a list
# The small line under a file that is there twice. $version: the other copy's version.
pages-row-spare = лишняя копия: рядом стоит { $version } — игра возьмёт только одну
# Under a file in the list that is no mod the game would load; -why with what is wrong with it (scan-file-broken and the like).
pages-row-not-mod = не похож на мод — игра его не загрузит
pages-row-not-mod-why = не похож на мод — игра его не загрузит ({ $why })
# Under a library no mod needs.
pages-row-unused = сейчас никому не нужен
# Under a library. $names: the mods that need it.
pages-row-needed = нужен для: { $names }
pages-row-remove-tip = Уберу в бэкап — вернуть можно в окне «{ history-title }»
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

## The crashes page
pages-crashes-none = Вылетов не было
pages-crashes-none-text = Если игра вылетит, здесь появится, что сломалось, какие моды в этом замешаны и что попробовать.
pages-crashes-calm = Сейчас всё спокойно
pages-crashes-calm-text = Последние вылеты больше не повторялись. Ниже — что тогда случилось, на всякий случай.
# $n: how many different crashes.
pages-crashes-fresh = Игра недавно вылетала: { $n } { $n ->
        [one] причина
        [few] причины
       *[many] причин
    }
pages-crashes-fresh-text = Одинаковые вылеты собраны вместе. У каждого: что сломалось, какие моды замешаны и что попробовать.
# A folded block. $n: how many old crashes.
pages-crashes-old = Старые вылеты — больше не повторялись ({ $n })
# A message at the bottom of the window: the game has just crashed, while Modivi was open (the crashes are read again by themselves).
pages-crashes-new = Игра вылетела. Что сломалось и что попробовать — в разделе «{ main-nav-crashes }».
# The same when the mod loader would not let the game start.
pages-crashes-new-startup = Игра не запустилась. Почему и что сделать — в разделе «{ main-nav-crashes }».

## A crash card: the headline. $n: how many times it happened (1: no number said).
pages-crash-report = Игра вылетела{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } раза
       *[many] {" "}{ $n } раз
    }
pages-crash-startup = Игра не запустилась{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } раза
       *[many] {" "}{ $n } раз
    }
pages-crash-driver = Сломался драйвер видеокарты{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } раза
       *[many] {" "}{ $n } раз
    }
pages-crash-memory-out = Компьютеру не хватило памяти{ $n ->
        [1] {""}
        [one] {" "}{ $n } раз
        [few] {" "}{ $n } раза
       *[many] {" "}{ $n } раз
    }

## A crash card
pages-crash-open-log = Открыть журнал
pages-crash-open-report = Открыть отчёт
pages-crash-open-tip = Откроется в Блокноте
pages-crash-open-gz-tip = Покажу файл в папке: он сжат
# What the game was busy with. $kind: block, mob, item or picture; $name: its name.
pages-crash-where = Где сломалось: { $kind ->
        [block] блок
        [mob] моб
        [item] предмет
       *[picture] картинка
    } «{ $name }»
# A small heading over the mods involved.
pages-crash-suspects = Кто замешан
# Under a resource pack's name.
pages-crash-pack = ресурспак: меняет то, на чём сломалась игра, и был тогда включён
pages-crash-pack-off-tip = Выключу пак в настройках игры. Включить обратно — одной кнопкой.
# $n: how many games went fine since.
pages-crash-calm = После этого ты играл ещё { $n } { $n ->
        [one] раз
        [few] раза
       *[many] раз
    }, и вылет не повторился.
# $ago: how long ago ("2 часа назад"); $steps: up to three of the changes, joined; $rest: how many more
# were not named.
pages-crash-after = Вылеты начались после изменений { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}и ещё { $rest }
    }. Если до них всё работало — верни как было.
pages-crash-undo = Вернуть как было
# $ago: how long ago ("2 часа назад").
pages-crash-changed-since = После этого вылета ты уже менял моды ({ $ago }). Зайди в игру и проверь, повторяется ли он.
pages-crash-later = После этого игра запускалась, но ещё не было игры, где ты зашёл в мир и спокойно вышел. Как только будет — вылет уйдёт в старые.
pages-crash-came-back = Этот вылет уже пропадал и потом возвращался.
# A folded block with the report's own lines.
pages-crash-details = Подробности
pages-crash-hide = Убрать с главной
pages-crash-show = Вернуть на главную
pages-crash-started = После этого игра уже запускалась.
# $list: the shader packs, joined.
pages-crash-shaders = Шейдеры во время вылетов: { $list }
# In the list of shader packs: none was on.
pages-crash-shaders-off = выключены
# $memory: how much, as in the report, with "MiB" put in words (pages-crash-mib): "12288 МБ".
pages-crash-memory = Памяти у игры было до { $memory }
# The unit "MiB" of the crash report.
pages-crash-mib = МБ
# $list: the dates and times of the crashes.
pages-crash-times = Когда: { $list }

## A crash card: what changed since the last game without a crash. $calm: when that game was ("2 ноября, 19:07").
pages-changed-none = С последней игры без вылета ({ $calm }) моды и ресурспаки не менялись.
pages-changed-head = Что изменилось с последней игры без вылета ({ $calm })
# $name: a pack, mod or library; $version: its version.
pages-changed-pack-on = Включён ресурспак «{ $name }»
pages-changed-pack-off = Выключен ресурспак «{ $name }»
pages-changed-added-mod = Добавлен мод «{ $name }» { $version }
pages-changed-added-library = Добавлена библиотека «{ $name }» { $version }
pages-changed-removed-mod = Убран мод «{ $name }»
pages-changed-removed-library = Убрана библиотека «{ $name }»
# $then: the version before; $now: the version after.
pages-changed-version = «{ $name }»: была версия { $then }, стала { $now }
# Next to a change: the same mod is also among the ones involved.
pages-changed-suspect = он же замешан в вылете
# Hover text on "Другие версии". $version: the version before.
pages-changed-versions-tip = Можно вернуть прежнюю версию { $version }
# $n: how many more changes are not shown.
pages-changed-more = и ещё { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }

## A crash card: things to try, with their buttons
# $gb: how many gigabytes of memory to give the game.
pages-tip-memory = Поставить { $gb } ГБ
pages-tip-memory-tip = Поменяю память в твоей установке в лаунчере. Вернуть можно в окне «{ history-title }».
# Copies the path to the game's Java (shown on hover); then says it is done for a moment.
pages-tip-copy-path = Скопировать путь
pages-tip-copied = Скопировано
pages-tip-graphics = Настройки графики
pages-tip-graphics-tip = Откроются настройки графики Windows
pages-tip-versions-tip = Поставить другую версию этого мода
pages-tip-cleanup-tip = Сколько места что занимает, и удалить старое

## A crash card: a mod involved, and why (a small line under its name)
pages-why-named = его назвал загрузчик модов
# What the game was busy with belongs to this mod. $kind: block, mob, item, picture, or "" when not known.
pages-why-owner = { $kind ->
        [block] это его блок
        [mob] это его моб
        [item] это его предмет
        [picture] это его картинка
       *[other] это его вещь
    }
pages-why-code = его код работал в момент ошибки
pages-why-mixin = встроил свой код в игру там, где она сломалась
pages-why-engine = через него проходят почти все ошибки — сам он виноват редко
# Added after the reason, after a dot.
pages-why-gone = сейчас не установлен
# $then: its version at the crash; $now: the installed one.
pages-why-updated = с тех пор обновлён: был { $then }, стал { $now }

## A crash card: what the mods' authors know (reports on their GitHub pages)
pages-authors-looking = Ищу, знают ли авторы мода про эту ошибку…
pages-authors-search = Поискать у авторов мода
pages-authors-search-tip = Поищу похожие сообщения об ошибках на странице мода на GitHub
# $error: why it failed.
pages-authors-error = Не получилось поискать у авторов: { $error }
pages-authors-none = Похожих сообщений у авторов мода не нашлось.
pages-authors-open = Открыть страницу ошибок мода
pages-authors-open-tip = Там можно рассказать авторам о вылете
# A small heading over the reports when they surely are about this crash.
pages-authors-known = Авторы мода знают про эту ошибку
# The same when they only look alike.
pages-authors-alike = У авторов мода есть похожее — возможно, это оно
# Under a report's title. $name: the mod; $number: the report's number; $state: open, fixed or closed (the
# error, feminine in Russian); $when: when it was last updated ("1 ноября").
pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] ещё не исправлена
        [fixed] отмечена исправленной: поможет новая версия мода
       *[closed] закрыта без исправления
    } · обновлено { $when }

## A mod's page

pages-settings-mod-tip = Настройки этого мода — те же, что в нём самом

pages-settings-shader-tip = Настройки этого шейдера — те же, что в Iris

pages-one-shader = Выбери один шейдер. Одновременно работает только один.

pages-fix-wait = Исправления уже в очереди или версии модов закреплены.
