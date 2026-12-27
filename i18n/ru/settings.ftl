# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

## The page's head. $name: the mod, the shader pack, or a settings file.
settings-mod-title = Настройки «{ $name }»
settings-mod-about = Те же настройки, что в самом моде. Всё сохранённое можно вернуть в окне «{ history-title }».
# The same, for the settings files of a server («Свой сервер»).
settings-server-about = Файлы настроек на сервере. Всё сохранённое можно вернуть в «{ history-title }» этого сервера.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Файлы настроек сервера и его модов. Сломанные — сверху: из-за них сервер может не запуститься. Всё сохранённое можно вернуть в «{ history-title }» этого сервера.
settings-shader-title = Шейдер «{ $name }»
settings-shader-about = Те же настройки, что в Iris. Заработают, когда игра запустится с этим шейдером.
# The same name on its tile in «Ещё» and in Ctrl+K (a page, and the heading of found settings).
settings-all-title = Настройки модов
settings-all-about = Файлы настроек всех модов и шейдеры. Сломанные — сверху: из-за них игра может не запуститься.
settings-search = Найти настройку
settings-loading = Читаю настройки…
settings-save = Сохранить
    .tip = Сначала покажет, что поменяется. Старый файл уйдёт в бэкап — его можно вернуть.
settings-undo = Отменить изменения
    .tip = Вернуть всё, как записано в файле сейчас
# The question after «Отменить изменения» is pressed; its main button is `settings-undo`, `.stay` keeps the changes.
settings-undo-ask = Отменить изменения?
    .text = Вернётся всё, как записано в файле сейчас.
    .stay = Оставить
# The bar at the bottom while something is not saved. $n: how many settings have another value.
settings-changed = { $n ->
        [one] { $n } настройка изменена и ещё не сохранена
        [few] { $n } настройки изменены и ещё не сохранены
       *[many] { $n } настроек изменено и ещё не сохранено
    }
settings-changed-some = Есть изменения, они ещё не сохранены
# Iris's own button: options.iris.reset.
settings-defaults = Сбросить
    .tip = Поставить все настройки шейдера так, как задумал его автор

## Going back with changes not saved
settings-leave = Сохранить изменения?
    .text = Настройки изменены, но ещё не сохранены.
settings-leave-drop = Не сохранять
settings-leave-stay = Остаться

## The look at the changes before saving
settings-check = Проверь, что поменяется
    .text = Всё так, как нужно? Если что-то сдвинулось случайно, нажми «Вернуть» рядом с ним.
settings-check-warn = Если значение не подойдёт, мод или шейдер может сломаться, а игра — не запуститься. Тогда в окне «{ history-title }» можно вернуть, как было.
# The tip of the save button while it waits a few seconds: why.
settings-check-wait = Подожди пару секунд и посмотри список: вдруг что-то поменялось случайно
settings-check-back = Назад к настройкам
    .tip = Пока ничего не сохранять
# Puts one setting back. $value: what it was.
settings-check-keep = Вернуть
    .tip = Оставить, как было: { $value }
# A setting written into the file as text. $value: its value.
settings-check-new = Новая настройка: { $value }
# A setting taken out of the file as text. $value: what it was.
settings-check-gone = Убрана из файла, было: { $value }
# Only notes or spaces changed in the file. $file: the file.
settings-check-text-only = Изменён текст файла «{ $file }».

## A mod's settings
settings-none = У этого мода нет файлов настроек, которые Modivi умеет менять.
settings-nothing-found = Ничего не нашлось.
# $key: where the setting is in the file ("client.render.fog").
settings-key-tip = В файле: { $key }
# In the tip over a setting: $from and $to are numbers as the file writes them.
settings-tip-range = Можно от { $from } до { $to }
settings-tip-default = По умолчанию: { $value }
settings-default = По умолчанию
    .tip = Вернуть, как задумано в моде: { $value }
# A switch's value, in settings-default.tip.
settings-on = вкл.
settings-off = выкл.
# A part of a file is long. $n: how many settings more.
settings-more = Показать ещё { $n }
settings-as-text = Как текст
    .tip = Показать весь файл, как он записан, и поправить вручную
settings-as-list = Списком
settings-file-gone = Этого файла пока нет: мод запишет его заново, когда игра запустится.
settings-locked = Этот файл Modivi не меняет: буквы в нём записаны по-старому и при сохранении испортились бы.
settings-only-lists = Здесь только списки. Их можно поправить, открыв файл как текст.
settings-not-sure = Этот файл Modivi понимает не до конца: его можно поменять только как текст, и ошибки в нём Modivi не проверит.
settings-text-ok = Ошибок нет
settings-text-bad = Ошибка в строке { $line }: { $why }.

## A broken file. $line: the line; $why: one of settings-why-*.
settings-broken-title = Этот файл сломан
settings-broken-text = Ошибка в строке { $line }: { $why }. Пока файл такой, игра может не запуститься.
settings-back-good = Вернуть как было
    .tip = Поставить последнюю целую копию этого файла — Modivi сохраняет их сам
settings-reset = Сбросить
    .tip = Убрать файл в бэкап: мод запишет его заново, как задумано, когда игра запустится.
settings-mend = Исправить вручную

## What is wrong in a broken file (after "Ошибка в строке 4:")
settings-why-empty = файл пустой
settings-why-cut = файл обрывается, не хватает закрывающей скобки
settings-why-quote = не закрыты кавычки
settings-why-comment = не закрыт комментарий
settings-why-colon = после имени настройки нет двоеточия
settings-why-comma = между настройками не хватает запятой
settings-why-extra = после конца файла есть что-то лишнее
settings-why-odd = непонятная запись

## A shader pack's settings (Iris's own words where it has them: options.iris.profile, .profile.custom, .reset)
settings-shader-none = У этого шейдера нет своих настроек.
# The first part of the settings, where the others open from.
settings-shader-main = Главное
settings-shader-profile = Профиль
    .tip = Готовые наборы настроек от автора шейдера: от самых быстрых до самых красивых
settings-shader-own = Пользовательский

## Every settings file (from «Ещё»)
# In place of the lists when there is nothing in them.
settings-all-empty = Настроек пока нет. Моды создают свои файлы настроек, когда игра запускается вместе с ними.
settings-all-broken = Сломаны
settings-all-mods = Моды
settings-all-shaders = Шейдеры
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Файлы сервера
settings-all-other = Другие файлы
    .text = Эти файлы не вышло связать с модом по имени.
# $n: how many settings files a mod has.
settings-all-files = { $n ->
        [one] { $n } файл настроек
        [few] { $n } файла настроек
       *[many] { $n } файлов настроек
    }
settings-all-broken-pill = сломан

settings-rejected = Это значение не подходит. Я оставил прежнее.

## File navigation, sources and external changes
settings-unread = Не удалось прочитать файл. { $why }
settings-shader-new = Файл появится при сохранении.
settings-invalid = Проверь значение и формат записи.
settings-source-mod = Из языкового файла автора
settings-source-file = Комментарий в файле
settings-source-key = Modivi составил название из ключа.
settings-source = Откуда взято название
settings-tip-text = Совет Modivi · «Как текст» открывает тот же файл с твоими правками.
settings-external = Файл изменился или стал недоступен. Черновик сохранён в этом окне.
settings-initial = При открытии
settings-on-disk = В файле
settings-draft = В черновике
settings-compare = Сравнить версии
settings-take-disk = Отбросить мои правки файла
settings-keep-mine = Перенести мои значения
settings-no-merge = Безопасно перенести значения не получилось. Скопируй нужный текст из черновика перед отказом от правок.
settings-old-copy = Целая копия может быть старее последних изменений. Проверь её перед заменой.
settings-files-changed = Файлов с правками · { $n }
settings-files-tip = На следующем шаге выбери файлы. Остальные правки останутся в редакторе.
