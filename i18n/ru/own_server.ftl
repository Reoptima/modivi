# Texts of src/own_server/: «Свой сервер», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client («клиент»), its mods the client pack
# («клиентская сборка»); a mod is client-side, server-side or needed on both (Modrinth's «Клиент», «Сервер»,
# «Клиент и сервер»).
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

# The page's name: «Ещё», Ctrl+K and «Поделиться сборкой» take it from here.
own_server-title = Свой сервер
own_server-about = Сервер в папке на этом компьютере: Modivi сверит его моды с клиентской сборкой и поможет их синхронизировать.
own_server-empty = Покажи Modivi папку своего сервера
    .text = В ней лежат [server.properties](term-properties), папка mods и файл запуска. Modivi сохранит результаты проверки в папке modivi. Сам сервер не запустится.
own_server-add-first = Выбрать папку сервера
own_server-add = Добавить сервер
    .tip = Выбрать ещё одну папку сервера
own_server-forget = Убрать из списка
    .tip = Сервер пропадёт только из этого списка. Его папка и файлы останутся как были.
# The title of the system's window for picking a folder.
own_server-pick = Где лежит твой сервер?
own_server-reading = Читаю папку сервера…
own_server-checking = Проверяю моды сервера…
# $folder: the folder's path.
own_server-gone = В папке { $folder } больше нет сервера: её переместили или удалили.

## What a picked folder is
own_server-is-game = Это папка игры, а не сервера
    .text = В { $folder } лежат файлы клиента. Для сервера выбери папку, где лежит [server.properties](term-properties).
own_server-as-game = Открыть как игру
own_server-not-server = Здесь нет сервера
    .text = В { $folder } нет ни [server.properties](term-properties), ни файлов, которые ставит сервер. Выбери папку, из которой сервер запускают.
own_server-both = Здесь и игра, и сервер
    .text = В { $folder } лежат файлы и клиента, и сервера. Открыть эту папку как сервер?
    .ok = Открыть как сервер

## The server's card
own_server-on = Запущен
own_server-off = Выключен
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } без модов
own_server-runs-unknown = { $engine } · версию игры узнать не получилось
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = На сервере нет [загрузчика модов](term-loader): моды останутся в папке и работать не будут.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Сервер отвечает на [{ $address }](term-address): игроков { $online } из { $max }
    .note = Пока сервер запущен, Modivi его файлы не меняет. Смотреть и сравнивать можно.
own_server-held = Сервер запущен: его файлы заняты
own_server-silent = На [{ $address }](term-address) никто не отвечает: сервер выключен
own_server-eula-none = Сервер ещё ни разу не запускали. При первом запуске он создаст файл eula.txt и сразу остановится: так он просит принять [EULA](term-eula).
own_server-eula-false = Сервер не запустится, пока в eula.txt не написано eula=true: так принимают [EULA](term-eula). Прочитай соглашение и, если согласен, поменяй сам: Modivi за тебя не соглашается.
own_server-eula-read = Прочитать EULA
own_server-eula-open = Открыть eula.txt
    .tip = Файл откроется в программе для текста: поменяй там false на true и сохрани
own_server-again = { common-check-again }
    .tip = Прочитать папку сервера ещё раз и спросить, запущен ли он
own_server-world = Открыть мир
    .tip = Карта мира этого сервера, его игроки и их достижения. Здесь мир только смотрят: Modivi в нём ничего не меняет.
own_server-folder = Открыть папку
own_server-history = { history-title }
    .tip = Что Modivi менял на этом сервере. Любое изменение можно вернуть.
# $n: how many problems.
own_server-problems = Что мешает серверу ({ $n })

## The server against the player's game, the client
own_server-verdict-in = [Клиентская сборка](term-client-pack) совпадает с сервером: с ней игроки смогут зайти
# $n: how many mods.
own_server-verdict-maybe = Моды те же, но { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    } в других версиях: сервер может не пустить игроков
own_server-verdict-out = С этой [клиентской сборкой](term-client-pack) на сервер не зайти
own_server-verdict-game = У сервера другая версия игры или другой [загрузчик модов](term-loader)
own_server-count-not-on-server = На сервере нет { $n } { $n ->
        [one] мода
       *[other] модов
    } из клиентской сборки
own_server-count-not-mine = В клиентской сборке нет { $n } { $n ->
        [one] мода
       *[other] модов
    } с сервера
own_server-count-other = { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    } в других версиях
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = Клиентская сборка — моды твоей игры { $game }
own_server-asking-modrinth = Ещё спрашиваю Modrinth, какие моды [клиентские](term-client-mod), а какие [серверные](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = У сервера { $server }, а у клиента { $mine }. Сначала нужны одна версия игры и один [загрузчик модов](term-loader): моды для другой версии там не запустятся.
# $engine: the server's loader.
own_server-loader-where = Загрузчик сервера Modivi не меняет. Его ставят установщиком сервера с сайта { $engine }.
own_server-loader-none = На сервере нет [загрузчика модов](term-loader). Его ставят установщиком сервера, например с сайта Fabric. Modivi его не трогает.
own_server-to-server = Синхронизировать с клиентом
    .tip = Поставить на сервер моды клиентской сборки, которые ему нужны, заменить другие версии на свои и убрать клиентские моды. Сначала покажу список с галочками.
    .ok = Синхронизировать
    .note = Менять буду в папке сервера «{ $name }». Всё заменённое и убранное уйдёт в копию: вернуть можно в «{ history-title }» этого сервера.
own_server-to-game = Взять с сервера
    .tip = Поставить в клиент моды с сервера, которых в нём нет, и их новые версии. Сначала покажу список с галочками.
    .ok = Взять
    .note = Возьму моды из папки сервера «{ $name }» и положу в твою игру. Вернуть можно в «{ history-title }».
own_server-share = Поделиться клиентской сборкой
    .tip = Отдать игрокам клиентскую сборку файлом, картинкой или по Wi-Fi. Если она совпадает с сервером, с ней можно зайти.
own_server-nothing = Менять нечего: всё и так совпадает
# A batch for a server that is running. $name: the server's folder.
own_server-running = Сервер «{ $name }» запущен
    .ok = { own_server-again }
    .note = Пока сервер запущен, моды не меняют: он держит их у себя, и новые заработают только после перезапуска. Останови сервер, потом нажми «{ own_server-again }».

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Клиент и сервер ({ $n })
    .text = Эти моды нужны и в [клиенте](term-client), и на сервере, причём в одних версиях: иначе сервер не пустит игрока.
own_server-group-server = Серверные моды ({ $n })
    .text = [Серверные моды](term-server-mod) работают только на сервере: в клиенте их нет, так и должно быть.
own_server-group-game = Клиентские моды ({ $n })
    .text = [Клиентские моды](term-client-mod) работают только в игре: серверу они не нужны.
own_server-group-unknown = Сторона не указана ({ $n })
    .text = Modrinth не знает эти моды, и сами моды не пишут свою [сторону](term-side). Реши сам.
# The client-side mods the server does not load by itself, each with a button.
own_server-group-notes = Просто к сведению ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: в клиенте { $mine }, на сервере { $theirs }
own_server-row-not-on-server = { $name } — нет на сервере
own_server-row-not-mine = { $name } — нет в клиенте
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Совпадают ({ $n }): { $names }
own_server-row-extra = { $name } — [клиентский мод](term-client-mod) на сервере: может помешать ему запуститься
own_server-row-skipped = { $name } — [клиентский мод](term-client-mod) на сервере: сервер его не загружает, можно убрать
own_server-row-unsure-mine = { $name } — в клиенте, на сервере нет
own_server-row-unsure-theirs = { $name } — на сервере, в клиенте нет

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Поставить на сервер
own_server-group-swap = На сервере другая версия — поставить из клиента
own_server-group-extra = Клиентские моды — убрать с сервера
own_server-group-out = Есть только на сервере, а нужны и клиенту — убрать с сервера
own_server-group-unsure = Сторона не указана — поставить на сервер
own_server-group-take = Поставить в клиент
own_server-group-newer = На сервере новее
own_server-group-unsure-game = Сторона не указана — поставить в клиент
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: с { $from } на { $to }{ $newer ->
        [theirs] {" "}(на сервере новее)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: с { $from } до { $to }
own_server-line-out = { $name }
# Under «Что останется как есть» of the window.
own_server-kept = { $name } — серверный мод, остаётся

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Плагины ({ $n })
own_server-plugins-none = Папка plugins пока пустая.
own_server-plugins-update-all = Обновить все ({ $n })
    .tip = Новые версии с Modrinth для этого сервера. Сначала покажу, что в них нового.
# The tip of a plugin's switch.
own_server-plugin-is-on = Плагин включён. Выключенный остаётся в папке, сервер его просто не загружает.
own_server-plugin-is-off = Плагин выключен. Включи, и сервер загрузит его при следующем запуске.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = только для Paper
own_server-plugin-not-on-modrinth = нет на Modrinth
own_server-plugin-settings = Настройки
# $version: the new version.
own_server-plugin-update = Обновить до { $version }
own_server-settings = Настройки сервера
    .tip = Свойства сервера (server.properties) и другие его файлы настроек — в том же окне, что и настройки модов
    .mods = Свойства сервера (server.properties) и настройки его модов из папки config — в том же окне, что и настройки модов игры
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = это не плагин
own_server-plugin-is-mod = это мод, а не плагин: Paper и Spigot моды не запускают
own_server-plugin-broken = его plugin.yml не читается
# $file: the file; $why: one of the three above.
own_server-plugin-bad = В папке plugins лежит «{ $file }»: { $why }. Скорее всего, он там лишний.
own_server-plugin-twice = Плагин «{ $name }» лежит два раза. Сервер загрузит только один — старый лучше убрать.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = Плагину «{ $name }» нужен плагин «{ $dep }», а его нет. Без него «{ $name }» не запустится.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = «{ $name }» сделан для Minecraft { $api } и новее, а сервер — { $mc }. Сервер его не запустит.
own_server-plugin-paper-only = «{ $name }» работает только на Paper, а этот сервер — Spigot.
