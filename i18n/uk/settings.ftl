# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Налаштування «{ $name }»
settings-mod-about = Ті самі налаштування, що в самому моді. Усе збережене можна повернути у вікні «{ history-title }».
settings-server-about = Файли налаштувань на сервері. Усе збережене можна повернути у вікні «{ history-title }» цього сервера.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Файли налаштувань сервера та його модів. Зламані — нагорі: через них сервер може не запуститися. Усе збережене можна повернути у вікні «{ history-title }» цього сервера.
settings-shader-title = Шейдер «{ $name }»
settings-shader-about = Ті самі налаштування, що в Iris. Запрацюють, коли гра запуститься з цим шейдером.
settings-all-title = Налаштування модів
settings-all-about = Файли налаштувань усіх модів і шейдери. Зламані — згори: через них гра може не запуститися.
settings-search = Знайти налаштування
settings-loading = Читаю налаштування…
settings-save = Зберегти
    .tip = Спершу покаже, що зміниться. Старий файл піде в резервну копію — його можна повернути.
settings-undo = Скасувати зміни
    .tip = Повернути все, як зараз записано у файлі
settings-undo-ask = Скасувати зміни?
    .text = Усе стане таким, як зараз записано у файлі.
    .stay = Залишити
settings-changed = { $n ->
        [one] Змінено { $n } налаштування, ще не збережено
        [few] Змінено { $n } налаштування, ще не збережено
       *[many] Змінено { $n } налаштувань, ще не збережено
    }
settings-changed-some = Є зміни, ще не збережені
settings-defaults = Скинути
    .tip = Поставити всі налаштування шейдера так, як задумав його автор

settings-leave = Зберегти зміни?
    .text = Налаштування змінено, але ще не збережено.
settings-leave-drop = Не зберігати
settings-leave-stay = Залишитися

settings-check = Перевір, що зміниться
    .text = Усе так, як треба? Якщо щось зсунулося випадково, натисни «Повернути» поруч із ним.
settings-check-warn = Якщо значення не підійде, мод або шейдер може зламатися, а гра — не запуститися. Тоді у вікні «{ history-title }» можна повернути, як було.
settings-check-wait = Зачекай кілька секунд і переглянь список: раптом щось змінилося випадково
settings-check-back = Назад до налаштувань
    .tip = Поки нічого не зберігати
settings-check-keep = Повернути
    .tip = Залишити, як було: { $value }
settings-check-new = Нове налаштування: { $value }
settings-check-gone = Прибрано з файлу, було: { $value }
settings-check-text-only = Змінено текст файлу «{ $file }».

settings-none = У цього мода немає файлів налаштувань, які Modivi вміє змінювати.
settings-nothing-found = Нічого не знайшлося.
settings-key-tip = У файлі: { $key }
settings-tip-range = Можна від { $from } до { $to }
settings-tip-default = За замовчуванням: { $value }
settings-default = За замовчуванням
    .tip = Повернути, як задумано в моді: { $value }
settings-on = увімк.
settings-off = вимк.
settings-more = Показати ще { $n }
settings-as-text = Як текст
    .tip = Показати весь файл, як він записаний, і виправити вручну
settings-as-list = Списком
settings-file-gone = Цього файлу поки немає: мод запише його заново, коли гра запуститься.
settings-locked = Цей файл Modivi не змінює: літери в ньому записані по-старому і під час збереження зіпсувалися б.
settings-only-lists = Тут лише списки. Їх можна виправити, відкривши файл як текст.
settings-not-sure = Modivi не до кінця розуміє цей файл: його можна змінити лише як текст, і помилок у ньому Modivi не перевірить.
settings-text-ok = Помилок немає
settings-text-bad = Помилка в рядку { $line }: { $why }.

settings-broken-title = Цей файл зламаний
settings-broken-text = Помилка в рядку { $line }: { $why }. Поки файл такий, гра може не запуститися.
settings-back-good = Повернути як було
    .tip = Поставити останню цілу копію цього файлу — Modivi зберігає їх сам
settings-reset = Скинути
    .tip = Прибрати файл у резервну копію: мод запише його заново, як задумано, коли гра запуститься.
settings-mend = Виправити вручну

settings-why-empty = файл порожній
settings-why-cut = файл обривається, бракує закривної дужки
settings-why-quote = не закрито лапки
settings-why-comment = не закрито коментар
settings-why-colon = після назви налаштування немає двокрапки
settings-why-comma = між налаштуваннями бракує коми
settings-why-extra = після кінця файлу є щось зайве
settings-why-odd = незрозумілий запис

settings-shader-none = У цього шейдера немає власних налаштувань.
settings-shader-main = Головне
settings-shader-profile = Профіль
    .tip = Готові набори налаштувань від автора шейдера: від найшвидших до найгарніших
settings-shader-own = Користувацький

# In place of the lists when there is nothing in them.
settings-all-empty = Налаштувань поки немає. Моди створюють свої файли налаштувань, коли гра запускається разом із ними.
settings-all-broken = Зламані
settings-all-mods = Моди
settings-all-shaders = Шейдери
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Файли сервера
settings-all-other = Інші файли
    .text = Ці файли не вдалося пов’язати з модом за назвою.
settings-all-files = { $n ->
        [one] { $n } файл налаштувань
        [few] { $n } файли налаштувань
       *[many] { $n } файлів налаштувань
    }
settings-all-broken-pill = зламаний

settings-rejected = Це значення не підходить. Я залишив попереднє.

## File navigation, sources and external changes
settings-unread = Не вдалося прочитати файл. { $why }
settings-shader-new = Файл з’явиться під час збереження.
settings-invalid = Перевір значення та формат запису.
settings-source-mod = З мовного файлу автора
settings-source-file = Коментар у файлі
settings-source-key = Modivi створив назву з ключа.
settings-source = Звідки взято назву
settings-tip-text = Порада Modivi · Відкрий як текст, щоб побачити файл зі своїми змінами.
settings-external = Файл змінився або недоступний. Чернетка залишається в цьому вікні.
settings-initial = Під час відкриття
settings-on-disk = У файлі
settings-draft = У чернетці
settings-compare = Порівняти версії
settings-take-disk = Відкинути мої зміни файлу
settings-keep-mine = Перенести мої значення
settings-no-merge = Безпечно об’єднати значення не вдалося. Скопіюй потрібний текст, перш ніж відкинути чернетку.
settings-old-copy = Справна копія може бути старішою за останні зміни. Перевір її перед заміною.
settings-files-changed = Файлів зі змінами · { $n }
settings-files-tip = На наступному кроці вибери файли. Решта змін залишиться в редакторі.
