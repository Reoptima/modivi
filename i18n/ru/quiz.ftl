# Texts of src/launcher/quiz.rs and quiz_view.rs: «Подобрать моды» — the questions that pick mods (the mod loader,
# how one plays, what one wants) and the list of what goes in. The game's own buttons are named as the game names
# them in this language: «Открыть для сети» (menu.shareToLan), «Сетевая игра» (menu.multiplayer).

## The page. Its name is the one the menu, «Ещё», Ctrl+K and the catalog's note use.
quiz-title = Подобрать моды
quiz-about = Пара вопросов — и Modivi подберёт моды под то, как ты играешь. Ставит только то, чего ещё нет.
# Above each step's question, for a first start. $n: 1 or 2; $name: the step's name.
quiz-step = Шаг { $n } из 2: { $name }
quiz-step-loader = Загрузчик
quiz-step-wishes = Что нужно в игре
# The button to the second step.
quiz-next = Дальше

## The first step: the mod loader. Facts, not advice; the links are the loaders' own sites.
quiz-loader-question = Какой загрузчик модов поставить?
quiz-loader-about = Загрузчик запускает моды. Каждый мод сделан под свой загрузчик, поэтому от выбора зависит, какие моды можно поставить.
# Over the question, when «Поставить» on a mod led here from a game with no loader. $name: the mod.
quiz-mod-first = Чтобы поставить «{ $name }», игре нужен загрузчик модов, а его пока нет. Поставь загрузчик здесь, а потом вернись за модом в «{ main-nav-catalog }».
# A pill beside Fabric.
quiz-recommended = Рекомендуем
# How many mods Modrinth has for a loader. $mc: the game version; $count: the number, its thousands set apart.
quiz-count = Модов для Minecraft { $mc } на Modrinth: { $count }.
# The same, for the loader that has the most.
quiz-count-most = Больше всего модов для Minecraft { $mc } на Modrinth: { $count }.
# A link to a loader's site. $site: its address, as it is.
quiz-site = Сайт { $site }
quiz-fabric-first = К новым версиям игры обычно выходит первым: в день их выхода или раньше.
quiz-fabric-modivi = Modivi ставит его сам, вместе с Fabric API, и так же убирает — одной записью в «{ history-title }».
# A link to Fabric's guide for players.
quiz-fabric-guide = Как ставить и где искать моды
# $count: how many mods NeoForge has for Minecraft 1.21.1.
quiz-neoforge-old = Больше всего модов для NeoForge — на Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Для него и для Forge сделаны многие большие моды с техникой и магией — Create, Mekanism, Applied Energistics 2. К новым версиям игры они обычно выходят позже.
quiz-neoforge-how = Ставится своим установщиком с сайта NeoForge. Когда он встанет, Modivi заметит его и вернётся к этим вопросам.
# Facts from the Quilt FAQ.
quiz-quilt = Ответвление Fabric: запускает большинство модов для Fabric, а моды берут у него Fabric API. Загрузчик в бете с 2022 года; свою библиотеку QSL Quilt закрыл в декабре 2025-го. Modivi ставит его сам.
quiz-forge = Загрузчик, от которого в 2023 году отделился NeoForge. Нужен в основном для старых сборок. Ставится своим установщиком с сайта.
# $count: how many mods Forge has for Minecraft 1.20.1.
quiz-forge-old = Больше всего модов у Forge — для Minecraft 1.20.1: { $count }.
# The fold with the other two.
quiz-more-loaders = Ещё два загрузчика: Quilt и Forge
# Modrinth did not answer about the numbers (its words in the tip).
quiz-no-numbers = Сколько модов у каждого, сейчас не узнать: Modrinth не ответил.
# The bar at the foot of the first step. $loader: the one picked.
quiz-loader-bar = Загрузчик: { $loader }

## The second step: two questions, each answer a card with a tick.
quiz-with = Будешь играть с другими?
    .hint = Если только в одиночной игре, ничего не отмечай.
# «Открыть для сети»: the game's own button (menu.shareToLan).
quiz-host = Мой мир для друзей
    .text = В игре это кнопка «Открыть для сети»: друзья заходят по Wi-Fi рядом или через интернет.
# «Сетевая игра»: the game's own button (menu.multiplayer).
quiz-server = На сервере
    .text = Сервер из «Сетевой игры». Часть модов работает там, только если стоит и на сервере.
quiz-what = Что добавить?
    .hint = Можно выбрать несколько.
quiz-faster = Быстрее
    .text = Больше кадров, игра плавнее.
quiz-prettier = Красивее
    .text = Шейдеры: свет, тени, вода и небо.
quiz-handier = Удобнее
    .text = Карта, рецепты, подсказки, инвентарь.
quiz-new = Новое в игре
    .text = Мобы, блоки, приключения. Миры начнут зависеть от этих модов.

## «Что поставлю»: what goes in, a fold for each answer.
quiz-list = Что поставлю
# A fold's line. $wish: the answer («Удобнее»); $n: how many of its mods go in; $all: how many it has; $names: theirs.
quiz-group = { $wish }: { $n } из { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } из { $all }
# The same when none of them goes in.
quiz-group-none = { $wish }: ничего не поставлю
# While Modrinth is asked. $mc: the game version.
quiz-looking = Смотрю, что вышло для Minecraft { $mc }…
quiz-looking-new = Смотрю, какая версия игры подойдёт и что для неё вышло…
# Over the list, when the loader is not out for the game version shown ($shown): the one it goes to is $mc.
quiz-other-game = { $loader } с Fabric API для Minecraft { $shown } нет, поэтому поставлю его для Minecraft { $mc }.
# $error: why.
quiz-failed = Не получилось спросить Modrinth: { $error }
# Why a mod of the list does not go in, or what is done instead.
quiz-is-off = Уже есть, но выключен — включу
# $name: what does that job here already (a mod or a shader pack).
quiz-taken = Уже есть: { $name }
# $name: the mod here it does not go with.
quiz-refused = Не уживается с «{ $name }»
# $mc: the game version.
quiz-not-out = Для { $mc } пока нет
quiz-unasked = Не получилось узнать у Modrinth
quiz-needs-shaders = Нужен Iris: без него шейдер не покажется
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Что такое «{ $name }»: описание и картинки
# Nothing of a set is out yet (for Forge 26.3, the mods for speed). $loader, $mc: the game.
quiz-none-out = Для { $loader } { $mc } моды из этого набора пока не вышли.
# A link under that, to Modivi's page about a slow game.
quiz-speed-page = Что ещё можно сделать — «{ speed-title }»
# Under a fold: what does its jobs here already. $names: their names.
quiz-already = Уже есть: { $names }
# Who must have a mod when playing together: a pill, and what it means beside it.
quiz-who-host = только у тебя
    .tip = Друзьям ставить не нужно: они заходят без этого мода.
quiz-who-all = нужен у всех
    .tip = Работает, только когда стоит у всех, кто играет вместе, и на сервере.
# Under «На сервере».
quiz-server-about = Моды для скорости, карты и рецептов пустят на любой сервер. Моды с новыми блоками нужны те же, что стоят на сервере, — это покажет проверка сервера.
# Under «Новое в игре». The sections are the catalog's own.
quiz-new-about = Таких модов тысячи, и выбирать их лучше самому. В «{ main-nav-catalog }» есть разделы «{ ui-category-adventure }», «{ ui-category-mobs }», «{ ui-category-worldgen }» и «{ ui-category-decoration }».
quiz-new-find = Открыть «{ main-nav-catalog }»
# Under the list, when Fabric API goes in too.
quiz-api = И Fabric API — основа, она нужна почти всем модам для Fabric.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Основа
quiz-api-row = Нужна почти всем модам для Fabric: без неё многие из них не запустятся.
# No answer ticked.
quiz-nothing-asked = Отметь, что нужно в игре.

## What the mods of the sets do, a line each (the mods for speed say what «Игра тормозит?» says).
# «Моды» is the name of the button Mod Menu adds to the game's menu, as it is in this language.
quiz-mod-menu = В меню игры появится кнопка «Моды» со всеми модами и их настройками.
quiz-mod-iris = Показывает шейдеры и работает вместе с Sodium.
quiz-mod-oculus = Показывает шейдеры в игре с Forge.
quiz-mod-complementary = Шейдер: мягкий свет, тени, вода и облака. Включится сразу; выключить его можно в списке «{ pages-tab-shaders }».
quiz-mod-lights = Факел в руке светит вокруг, а не только поставленный.
quiz-mod-minimap = Маленькая карта в углу экрана.
quiz-mod-worldmap = Большая карта всего, что ты уже исследовал.
quiz-mod-jei = Рецепты всех предметов: что из чего крафтится.
quiz-mod-jade = Подсказка вверху экрана: что за блок или существо перед тобой.
quiz-mod-appleskin = Показывает, насколько еда насыщает.
quiz-mod-mousetweaks = Быстрее перекладывать предметы мышью и колёсиком.
quiz-mod-zoomify = Приближение, как в подзорной трубе, на одной клавише.
quiz-mod-e4mc = Даёт адрес твоего мира: по нему друзья заходят через интернет, без настройки роутера. Соединение идёт через серверы автора мода.
quiz-mod-voice = Голос с теми, кто играет в твоём мире. Работает в мире, открытом для сети по Wi-Fi рядом; через e4mc голос не идёт. Сам не отмечен: отметь, если хочешь говорить голосом.
# What a server changes for some of them.
quiz-server-jei = На сервере рецепты видны, только если JEI стоит и там.
quiz-server-minimap = Некоторые серверы не разрешают показывать на карте других игроков и мобов.

## NeoForge or Forge picked for a first start: their own installer puts them in. «Install client» is the installer's
## own option: it stays in English. $loader: NeoForge or Forge.
quiz-bar-first = Сначала поставь { $loader }
quiz-by-hand = Скачай установщик с сайта { $loader }, открой его, выбери «Install client» и подтверди. Установщик — это файл .jar; если он не открывается, на компьютере нет Java, и тогда проще выбрать Fabric. Когда загрузчик встанет, Modivi заметит его и откроет этот список.
quiz-pick-fabric = Выбрать Fabric

## The bar at the foot of the second step. $n: how many mods go in; $loader, $mc: the game.
quiz-bar = { $n ->
        [one] { $n } мод
        [few] { $n } мода
       *[many] { $n } модов
    } для { $loader } и Minecraft { $mc }
quiz-install = Поставить { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }
    .tip = Всё встанет одной записью в «{ history-title }» — и так же вернётся.
# In a narrow window the list is under the questions.
# In the bar when nothing of what is ticked needs to go in.
quiz-bar-none = Всё отмеченное уже есть
quiz-see-list = Посмотреть список

## Under the list: where to go on from here.
quiz-after = Когда моды встанут
    .catalog = Найти ещё моды
    .share = { sharing-title }
    .server = { server-title }

## The question before a first start: the loader and a new installation go into the launcher.
quiz-ask-new = Начать играть с модами?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Поставить { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }?
quiz-ok = Поставить
# $loader: Fabric or Quilt; $version: its version; $mc: the game version; $name: the new installation's name.
quiz-ask-what = Modivi поставит { $loader } { $version } для Minecraft { $mc } и добавит в лаунчер установку «{ $name }». Лаунчер сам выберет её.
quiz-ask-download = Саму игру { $mc } лаунчер скачает, когда ты нажмёшь в нём «{ starter-play }», поэтому первый запуск будет дольше обычного.
quiz-ask-close = Закрой лаунчер Minecraft перед этим: открытый лаунчер не увидит новую установку.
quiz-ask-open = Лаунчер Minecraft сейчас открыт. Закрой его, а потом нажми «{ quiz-ok }».
quiz-ask-safe = Моды из этих наборов не добавляют новых блоков и предметов, поэтому миры от них не зависят: любой можно потом выключить. А если что-то не понравится, всё вернётся в окне «{ history-title }».
# Into a game with mods, when the check before it finds something (the catalog's window).
quiz-ask-check = Если поставить эти моды, игра может не запуститься

## Another launcher's game. $launcher: Prism Launcher, Modrinth App… (names, as they are).
quiz-other-no-loader = В этой установке нет загрузчика модов. Его ставит { $launcher }: в настройках этой установки или в новой установке с Fabric. Когда загрузчик там появится, вернись сюда — Modivi подберёт моды.
# Above the questions, for a game with a loader. $loader, $version: the loader; $mc: the game version.
quiz-has-loader = Загрузчик: { $loader } { $version }, Minecraft { $mc }.
# After it, for another launcher's game.
quiz-loader-there = Загрузчик меняет { $launcher }, в настройках установки.

## The offer on the first page, for a game that has mods; the page itself is never opened by itself.
quiz-offer = Подобрать ещё моды?
    .text = Пара вопросов — и Modivi предложит моды для скорости, красоты, удобства и игры с друзьями. Поставит только то, чего ещё нет.
    .later = Не сейчас
    .never = Больше не спрашивать
