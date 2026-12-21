# Texts of src/server.rs: will a server let you in (one from the game's list, or any typed by its address). «Сетевая игра», «Добавить», «Несовместимая версия!»:
# the game's own words in this language (its lang files: menu.multiplayer, selectServer.add, multiplayer.status.incompatible).

## The window
# The same name on its card in «Ещё» and in the tour.
server-title = Проверить сервер
server-about = Спрашиваю серверы из твоего списка в игре («Сетевая игра») и тот, чей адрес впишешь, — так же, как их спрашивает сама игра. И только пока открыто это окно.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Адрес сервера
    .hint = Адрес сервера: play.example.org или 192.168.1.5
    .check = Проверить
server-empty = В игре пока нет серверов.
server-empty-how = Впиши адрес выше или добавь сервер в самой игре: нажми «Сетевая игра», а там «Добавить». Потом нажми здесь «Проверить снова».
server-asking = Спрашиваю сервер…
server-again = { common-check-again }
    .tip = Спросить все серверы ещё раз. Список серверов тоже прочитаю заново.
# What a server answered, on a coloured label.
server-verdict-in = Пустит
server-verdict-version = Версия подходит
server-verdict-maybe = Может не пустить
server-verdict-out = Не пустит
server-verdict-gone = Не отвечает
# Why there is no answer.
server-no-name = Такого адреса нет. Проверь, правильно ли он записан в игре.
server-closed = Сервер не отвечает: он выключен, или у него другой адрес или [порт](term-port).
server-silent = По этому адресу что-то есть, но отвечает оно не как сервер Minecraft.
# $version: the server's game version, as it names it ("Paper 1.21.4"). .named: its name holds no game version (a proxy:
# "Velocity 3.4.0"): $version is this game's, $server what the server calls itself.
server-same-game = Версия игры та же: { $version }.
    .named = Версия игры та же: { $version } ({ $server }).
# $theirs: the server's; $mine: this game's. .unnamed: the server gives its version no name (a proxy before it).
server-other-game = На сервере версия { $theirs }, а у тебя { $mine }. Игра скажет «Несовместимая версия!»: нужна та же версия, что на сервере.
    .unnamed = На сервере другая версия игры, а у тебя { $mine }. Игра скажет «Несовместимая версия!»: нужна та же версия, что на сервере.
# $online: playing now; $max: how many it lets in. .only: it names no number of places (0), but some play; .hidden: it
# names neither (0 of 0: it keeps how many play to itself).
server-players = Играют: { $online } из { $max }.
    .only = Играют: { $online }.
    .hidden = Сколько на нём игроков, сервер не говорит.
# $names: some of those playing.
server-players-names = Играют: { $online } из { $max } — { $names }.
    .only = Играют: { $online } — { $names }.
server-full = Сервер полный: пустит, когда кто-нибудь выйдет.
# $theirs: Forge or NeoForge; $mine: this game's loader ("Fabric", or "игра без модов").
server-other-loader = На сервере моды для { $theirs }, а у тебя { $mine }: с такими модами туда не зайти.
server-mods-none = На сервере нет модов, которые нужны и в игре.
# $n: how many mods.
server-mods-same = Все моды сервера есть и у тебя, в тех же версиях ({ $n }).
# $n: how many mods the server has that this game does not load; $names: some of them.
server-mods-missing = У тебя нет модов, которые есть на сервере ({ $n }): { $names }.
# The button. $n: how many.
server-get = Поставить недостающее ({ $n })
    .tip = Найду эти моды на Modrinth, в той же версии, что на сервере, и спрошу, что поставить.
server-get-looking = Ищу на Modrinth…
# One quiet line on a server's card: the last time the game joined it, the server did not let it in for mods it
# lacks (the game's log says so). $n: how many mods.
server-refused = В прошлый раз сервер не пустил: не хватило { $n } { $n ->
        [one] мода
       *[other] модов
    }
server-refused-get = Поставить
    .tip = Найти эти моды на Modrinth для твоей игры и спросить, что поставить
# A mod in another version here. $name: the mod; $theirs: the server's version; $ours: this game's.
server-mod-other = { $name }: на сервере { $theirs }, у тебя { $ours }.
server-mod-versions = Другие версии
    .tip = Все версии этого мода: можно поставить ту, что на сервере.
server-mods-cut = Сервер прислал не весь список модов: он слишком длинный. Проверил то, что пришло.
server-neoforge = Сервер на NeoForge: какие на нём моды, он заранее не говорит. Проверил только версию игры. Список модов обычно есть на сайте сервера или у его владельца.
server-no-mods = Сервер не говорит, какие на нём моды: так делают обычные серверы и серверы на Fabric. Проверил только версию игры. Список модов обычно есть на сайте сервера или у его владельца.
# How quick the server answers. $ms: milliseconds.
server-ms = Отклик: { $ms } мс

## The question before putting in the server's mods
# $server: the server's name.
server-get-title = Поставить моды для сервера «{ $server }»?
    .ok = Поставить
server-get-note = Моды беру только с Modrinth и сверяю каждый файл.
server-group-same = Нет у тебя — скачать с Modrinth ту же версию, что на сервере
server-group-near = Такой версии на Modrinth нет — поставить другую? Сервер может не пустить с ней.
server-group-newest = Не хватило на сервере — новая версия для твоей игры
# $name: the mod; $version: its version.
server-get-line = { $name } { $version }
# $theirs: the server's version; $ours: the one Modrinth has for this game.
server-near-line = { $name }: на сервере { $theirs }, на Modrinth есть { $ours }
# $n: how many; $names: which.
server-get-not-found = Не нашёл на Modrinth для твоей игры ({ $n }): { $names }. Спроси у владельца сервера, где их взять: часто у сервера есть свой файл сборки. Если сейчас нет интернета, попробуй позже.
server-get-none = Не нашёл эти моды на Modrinth для твоей игры. Спроси у владельца сервера файл его сборки.
