# Texts of src/net.rs: Modrinth, Fabric and the launcher.

## Links on a mod's page, from Modrinth (link texts; "Исходники" is jar-link-sources)
net-link-report = Сообщить об ошибке
net-link-wiki = Вики
net-link-donate = Поддержать автора

## Memory for the game. $gb: whole gigabytes.
net-gb = { $gb } ГБ
# Gigabytes with a fraction: "2,5 ГБ". $whole: the part before the decimal sign; $tenth: one digit after it.
net-gb-tenths = { $whole },{ $tenth } ГБ

## What a fix did (a line in the log, shown in the box that offers to undo it)
# $files: the names of what was put in, one or several joined with common-list-sep.
net-installed = Установлено: { $files }
# After a name in net-installed: something it needs (a mod, a resource pack) could not be put in. $error: its name and why
# ("Sodium: пропал интернет…"), or only why when the name is not known.
net-dep-failed = {" "}(не вышло поставить то, что для этого нужно, — { $error })
# In net-installed: Fabric API came from Fabric's own server, because Modrinth did not answer. $name: "Fabric API".
net-from-fabric = { $name } (с сайта Fabric)
net-already = Уже стоит
# A mod from someone else, put in, but the antivirus did not answer about it. $name: the mod; else its file.
net-installed-unchecked = Установлено: { $name }. Антивирус не ответил — проверить этот файл не удалось.
# $name: the mod (or pack) moved to the backup folder, as the game's check knows it; else its file.
net-backed-up = Убрано в бэкап: { $name }
# $name: the mod updated, as above; $version: its new version.
net-updated = Обновлено: { $name }, версия { $version }
# $name: the mod switched off, as above.
net-disabled = Выключено: { $name }
# $name: the mod (or pack, shader) switched on, as the game's check knows it.
net-enabled = Включено: { $name }
# $n: how many files came back.
net-restored = Возвращено как было: { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }
# $file: the settings file written anew.
net-wrote = Записаны настройки: { $file }
# $loader: Fabric Loader or Quilt Loader; $version: its new version.
net-loader-updated = { $loader } обновлён до { $version }
# The game version changed. $mc: the new game version; $loader and $version: its Fabric or Quilt Loader.
net-launcher-switched = Лаунчер переключён на Minecraft { $mc } ({ $loader } { $version })
net-memory-set = Теперь игра может брать до { $gb } ГБ памяти

## Why something did not work. Mostly shown after "Не получилось: ", so they start with a small letter.
# Something broke inside the app while asking.
net-failed = сбой
# $loader: Fabric Loader or Quilt Loader; their site did not send the new version's description.
net-loader-no-profile = { $loader } не прислал описание версии
# NeoForge or Forge: Modivi does not put them in itself. $loader: its name.
net-loader-by-hand = { $loader } ставится только своим установщиком с сайта { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Не вышло поставить { $loader } в эту версию: её файл устроен не так, как у установщика, и непонятно, что в нём можно менять. В нём ничего не изменено. Обычную версию рядом поставит установщик с сайта { $loader }.
net-no-launcher-profile = в лаунчере нет профиля с версией { $version }
# $loader: Fabric, Quilt, Forge or NeoForge; $mc: the game version.
net-no-version = на Modrinth нет версии под { $loader } { $mc }
# The same for the game without a mod loader.
net-no-version-plain = на Modrinth нет версии для игры { $mc } без модов
# The same for what no loader runs (a resource pack, a shader), and for a required project, which may be one.
net-no-version-any = на Modrinth нет версии для игры { $mc }
net-no-files = у этой версии нет файлов
net-odd-path = странный путь
# $url: the address a file was to come from (not Modrinth's).
net-suspicious-link = подозрительная ссылка: { $url }
net-odd-name = странное имя файла: { $file }
# The antivirus found a threat in a mod from someone else. $file: its file.
net-danger = антивирус нашёл опасное в «{ $file }» — этот мод не поставлен
net-github-wait = GitHub просит подождать минуту: слишком много поисков подряд

## Errors while reading a new version's description from Modrinth without downloading it
net-read-enough = прочитано достаточно
net-no-ranges = сервер не отдаёт файл по частям
net-before-start = до начала файла
# Why a new version on Modrinth was not looked into (after the mod's name, so a small letter first).
net-no-size = неизвестен размер
net-unreadable = не удалось прочитать

## Why a file did not come (after the file's name, and after "Не получилось: ", so a small letter first)
# $name: the mod, the pack (its file if the name is not known); $why: one of the reasons below.
net-file-failed = { $name }: { $why }
net-why-offline = пропал интернет. «Повторить» продолжит с того места, где оборвалось.
net-why-broke = связь обрывалась три раза. «Повторить» продолжит с того места, где оборвалось.
# The same when «Загрузка по частям» is off: the button beside it turns it on.
net-why-broke-parts = связь обрывалась три раза. «{ queue-parts }» продолжит с того места, где оборвалось.
# $site: Modrinth, or Fabric for Fabric API from its own server.
net-why-down = { $site } сейчас не отвечает. Попробуй через пару минут.
net-why-closed = { $site } не пускает из этой сети.
net-why-gone = этого файла больше нет на { $site }.
net-why-spoilt = файл дважды пришёл испорченным.
net-why-full = на диске не хватает места.
net-why-denied = нет права записывать в папку игры.
net-why-locked = файл занят другой программой — скорее всего, игрой или лаунчером.
net-why-stopped = остановлено.
# Why a request failed, in words (net::say), shown after "Не получилось: " and the like, so a small letter first.
# $site: Modrinth, GitHub or Fabric.
net-say-net = нет связи с { $site }. Проверь интернет.
net-say-down = { $site } сейчас не отвечает. Попробуй через пару минут.
net-say-closed = { $site } не пускает из этой сети.
net-say-busy = { $site } просит подождать минуту: слишком много запросов подряд.
net-say-old = { $site } больше не отвечает этой версии Modivi. Обнови Modivi.
# The site's certificate is not good on the date the computer shows: $year, $month and $day (two digits each).
net-say-clock = не удаётся проверить, что это { $site }: похоже, часы компьютера показывают не то время. Сегодня на них { $day }.{ $month }.{ $year }. Проверь дату и время.
# The site's certificate is not one the computer trusts.
net-say-swapped = что-то между Modivi и { $site } подменяет соединение: чаще всего антивирус, школьная или рабочая сеть. Попробуй из другой сети.
net-say-gone = на { $site } этого нет: может, его убрали.
net-say-odd = { $site } ответил что-то непонятное. Попробуй ещё раз чуть позже.

# An installation of the Minecraft launcher with a game folder of its own, made or taken away. $name: its name.
net-install-made = В лаунчере Minecraft появилась установка «{ $name }»
net-install-there = Установка «{ $name }» уже есть в лаунчере Minecraft
net-install-removed = Установка «{ $name }» убрана: её папка в копиях Modivi
net-install-gone = В лаунчере Minecraft нет установки «{ $name }»
net-install-open = Сначала закрой игру в установке «{ $name }»
net-install-made-in = В { $launcher } появилась установка «{ $name }»
net-install-folder = Папка «{ $path }» уже занята: дай установке другое название
net-install-unsafe = Папку «{ $path }» Modivi целиком не уберёт: это не папка одной игры. Убери установку в самом лаунчере Minecraft, а папку разбери сам

net-settings-stale = Настройки в файле «{ $file }» изменились. Я оставил их как есть. Открой настройки заново.

# Old queued settings write without the original fingerprint.
net-settings-legacy = У старого задания нет исходной версии файла. Открой настройки заново и повтори правку.
