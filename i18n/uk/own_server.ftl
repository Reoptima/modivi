# Texts of src/own_server/: «Свій сервер», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client («клієнт»), its mods the client pack
# («клієнтська збірка»); a mod is client-side, server-side or needed on both (Modrinth's «Клієнт», «Сервер»,
# «Клієнт та сервер»).
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

# The page's name: «Ще», Ctrl+K and «Поділитися клієнтською збіркою» take it from here.
own_server-title = Свій сервер
own_server-about = Сервер у теці на цьому комп’ютері: Modivi звірить його моди з клієнтською збіркою і допоможе їх синхронізувати.
own_server-empty = Покажи Modivi теку свого сервера
    .text = У ній є [server.properties](term-properties), папка mods і файл запуску. Modivi збереже результати в папці modivi. Сервер не запуститься.
own_server-add-first = Вибрати теку сервера
own_server-add = Додати сервер
    .tip = Вибрати ще одну теку сервера
own_server-forget = Прибрати зі списку
    .tip = Сервер зникне тільки з цього списку. Його тека й файли залишаться як були.
# The title of the system's window for picking a folder.
own_server-pick = Де лежить твій сервер?
own_server-reading = Читаю теку сервера…
own_server-checking = Перевіряю моди сервера…
# $folder: the folder's path.
own_server-gone = У теці { $folder } більше немає сервера: її перемістили або видалили.

## What a picked folder is
own_server-is-game = Це тека гри, а не сервера
    .text = У { $folder } лежать файли клієнта. Для сервера вибери теку, де лежить [server.properties](term-properties).
own_server-as-game = Відкрити як гру
own_server-not-server = Тут немає сервера
    .text = У { $folder } немає ні [server.properties](term-properties), ні файлів, які створює сервер. Вибери теку, з якої сервер запускають.
own_server-both = Тут і гра, і сервер
    .text = У { $folder } лежать файли і клієнта, і сервера. Відкрити цю теку як сервер?
    .ok = Відкрити як сервер

## The server's card
own_server-on = Запущений
own_server-off = Вимкнений
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } без модів
own_server-runs-unknown = { $engine } · версію гри дізнатися не вдалося
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = На сервері немає [завантажувача модів](term-loader): моди залишаться в папці й не працюватимуть.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Сервер відповідає на [{ $address }](term-address): гравців { $online } з { $max }
    .note = Поки сервер запущений, Modivi його файли не змінює. Дивитися й порівнювати можна.
own_server-held = Сервер запущений: його файли зайняті
own_server-silent = На [{ $address }](term-address) ніхто не відповідає: сервер вимкнений
own_server-eula-none = Сервер ще жодного разу не запускали. Під час першого запуску він створить файл eula.txt і одразу зупиниться: так він просить прийняти [EULA](term-eula).
own_server-eula-false = Сервер не запуститься, поки в eula.txt не написано eula=true: так приймають [EULA](term-eula). Прочитай угоду і, якщо згоден, зміни сам: Modivi за тебе не погоджується.
own_server-eula-read = Прочитати EULA
own_server-eula-open = Відкрити eula.txt
    .tip = Файл відкриється в програмі для тексту: заміни там false на true і збережи
own_server-again = { common-check-again }
    .tip = Прочитати теку сервера ще раз і спитати, чи він запущений
own_server-world = Відкрити світ
    .tip = Карта світу цього сервера, його гравці та їхні досягнення. Тут світ лише дивляться: Modivi нічого в ньому не змінює.
own_server-folder = Відкрити теку
own_server-history = { history-title }
    .tip = Що Modivi змінював на цьому сервері. Будь-яку зміну можна повернути.
# $n: how many problems.
own_server-problems = Що заважає серверу ({ $n })

## The server against the player's game, the client
own_server-verdict-in = [Клієнтська збірка](term-client-pack) збігається із сервером: з нею гравці зможуть зайти
# $n: how many mods.
own_server-verdict-maybe = Моди ті самі, але { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    } в інших версіях: сервер може не пустити гравців
own_server-verdict-out = З цією [клієнтською збіркою](term-client-pack) на сервер не зайти
own_server-verdict-game = У сервера інша версія гри або інший [завантажувач модів](term-loader)
own_server-count-not-on-server = На сервері немає { $n } { $n ->
        [one] мода
       *[other] модів
    } із клієнтської збірки
own_server-count-not-mine = У клієнтській збірці немає { $n } { $n ->
        [one] мода
       *[other] модів
    } із сервера
own_server-count-other = { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    } в інших версіях
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = Клієнтська збірка — моди твоєї гри { $game }
own_server-asking-modrinth = Ще питаю Modrinth, які моди [клієнтські](term-client-mod), а які [серверні](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = У сервера { $server }, а в клієнта { $mine }. Спершу потрібні одна версія гри й один [завантажувач модів](term-loader): моди для іншої версії там не запустяться.
# $engine: the server's loader.
own_server-loader-where = Завантажувач сервера Modivi не змінює. Його ставлять встановлювачем для сервера з сайту { $engine }.
own_server-loader-none = На сервері немає [завантажувача модів](term-loader). Його ставлять встановлювачем для сервера, наприклад із сайту Fabric. Modivi його не чіпає.
own_server-to-server = Синхронізувати з клієнтом
    .tip = Поставити на сервер моди клієнтської збірки, які йому потрібні, замінити інші версії на свої й прибрати клієнтські моди. Спершу покажу список із прапорцями.
    .ok = Синхронізувати
    .note = Змінюватиму в теці сервера «{ $name }». Усе замінене й прибране піде в копію: повернути можна в «{ history-title }» цього сервера.
own_server-to-game = Взяти із сервера
    .tip = Поставити в клієнт моди із сервера, яких у ньому немає, та їхні нові версії. Спершу покажу список із прапорцями.
    .ok = Взяти
    .note = Візьму моди з теки сервера «{ $name }» і покладу в твою гру. Повернути можна в «{ history-title }».
own_server-share = Поділитися клієнтською збіркою
    .tip = Віддати гравцям клієнтську збірку файлом, картинкою або через Wi-Fi. Якщо вона збігається із сервером, з нею можна зайти.
own_server-nothing = Змінювати нічого: усе й так збігається
# A batch for a server that is running. $name: the server's folder.
own_server-running = Сервер «{ $name }» запущений
    .ok = { own_server-again }
    .note = Поки сервер запущений, моди не змінюють: він тримає їх у себе, а нові запрацюють тільки після перезапуску. Зупини сервер, потім натисни «{ own_server-again }».

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Клієнт і сервер ({ $n })
    .text = Ці моди потрібні і в [клієнті](term-client), і на сервері, до того ж в однакових версіях: інакше сервер не пустить гравця.
own_server-group-server = Серверні моди ({ $n })
    .text = [Серверні моди](term-server-mod) працюють лише на сервері: у клієнті їх немає, так і має бути.
own_server-group-game = Клієнтські моди ({ $n })
    .text = [Клієнтські моди](term-client-mod) працюють лише в грі: серверу вони не потрібні.
own_server-group-unknown = Сторона не вказана ({ $n })
    .text = Modrinth не знає цих модів, і самі моди не пишуть свою [сторону](term-side). Вирішуй сам.
own_server-group-notes = Просто до відома ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: у клієнті { $mine }, на сервері { $theirs }
own_server-row-not-on-server = { $name } — немає на сервері
own_server-row-not-mine = { $name } — немає в клієнті
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Збігаються ({ $n }): { $names }
own_server-row-extra = { $name } — [клієнтський мод](term-client-mod) на сервері: може завадити його запуску
own_server-row-skipped = { $name } — [клієнтський мод](term-client-mod) на сервері: сервер його не завантажує, можна прибрати
own_server-row-unsure-mine = { $name } — у клієнті є, на сервері немає
own_server-row-unsure-theirs = { $name } — на сервері є, у клієнті немає

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Поставити на сервер
own_server-group-swap = На сервері інша версія — поставити з клієнта
own_server-group-extra = Клієнтські моди — прибрати із сервера
own_server-group-out = Є тільки на сервері, а потрібні й клієнту — прибрати із сервера
own_server-group-unsure = Сторона не вказана — поставити на сервер
own_server-group-take = Поставити в клієнт
own_server-group-newer = На сервері новіші
own_server-group-unsure-game = Сторона не вказана — поставити в клієнт
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: з { $from } на { $to }{ $newer ->
        [theirs] {" "}(на сервері новіша)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: з { $from } до { $to }
own_server-line-out = { $name }
# Under «Що залишиться як є» of the window.
own_server-kept = { $name } — серверний мод, залишається

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Плагіни ({ $n })
own_server-plugins-none = Тека plugins поки порожня.
own_server-plugins-update-all = Оновити всі ({ $n })
    .tip = Нові версії з Modrinth для цього сервера. Спершу покажу, що в них нового.
# The tip of a plugin's switch.
own_server-plugin-is-on = Плагін увімкнений. Вимкнений лишається в теці, сервер просто його не завантажує.
own_server-plugin-is-off = Плагін вимкнений. Увімкни, і сервер завантажить його під час наступного запуску.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = тільки для Paper
own_server-plugin-not-on-modrinth = немає на Modrinth
own_server-plugin-settings = Налаштування
# $version: the new version.
own_server-plugin-update = Оновити до { $version }
own_server-settings = Налаштування сервера
    .tip = Властивості сервера (server.properties) та інші файли його налаштувань — у тому самому вікні, що й налаштування модів
    .mods = Властивості сервера (server.properties) і налаштування його модів із теки config — у тому самому вікні, що й налаштування модів гри
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = це не плагін
own_server-plugin-is-mod = це мод, а не плагін: Paper і Spigot моди не запускають
own_server-plugin-broken = його plugin.yml не читається
# $file: the file; $why: one of the three above.
own_server-plugin-bad = У теці plugins лежить «{ $file }»: { $why }. Імовірно, він там зайвий.
own_server-plugin-twice = Плагін «{ $name }» лежить двічі. Сервер завантажить лише один — старий краще прибрати.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = Плагіну «{ $name }» потрібен плагін «{ $dep }», а його немає. Без нього «{ $name }» не запуститься.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = «{ $name }» зроблений для Minecraft { $api } і новіших, а сервер — { $mc }. Сервер його не запустить.
own_server-plugin-paper-only = «{ $name }» працює лише на Paper, а цей сервер — Spigot.
