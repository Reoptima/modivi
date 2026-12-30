## AI apps of the player's own (Claude, ChatGPT and others) that work with the game through Modivi

# The part of «Настройки» → «Игра и Modivi». Modivi's answers to an AI app name this part by its title.
mcp-title = Нейросеть
mcp-about = Claude, ChatGPT или другая нейросеть на этом компьютере сможет работать с твоими модами через Modivi. Своей нейросети в Modivi нет.
# Three ticks, each under the one before. .hint: under the tick.
mcp-tools = Разрешить нейросети спрашивать Modivi
    .hint = Она увидит моды, проблемы, вылеты, настройки и названия миров.
mcp-deeds = Может менять игру
    .hint = Ставить, обновлять и выключать моды, менять настройки. Сначала покажет план.
mcp-alone = Делать сразу, без кнопки «{ mcp-plan-yes }»
    .hint = Нейросеть решает сама. Вернуть можно в «{ history-title }».
mcp-private = Ответы Modivi уходят нейросети, которую ты подключишь.
    .hint = Твоё имя в системе, ник, папки, адреса серверов и чат Modivi из ответов убирает.
# Under the ticks, beside `mcp-private`: an AI app may have ways to the files that are not Modivi's.
mcp-past = Галочки действуют на то, что нейросеть делает через Modivi.
    .hint = Если у неё есть свой доступ к файлам компьютера, она может менять игру и сама. Вернуть такие изменения Modivi не сможет.
mcp-connect-open = Подключить…
# Opens «Что менял Modivi», where the changes of an AI app are marked.
mcp-history = Что она меняла
mcp-moved = Modivi теперь лежит в другом месте, и нейросеть его не найдёт. Подключи её заново.

## The window that connects an AI app

mcp-connect = Подключить нейросеть
mcp-connect-needs = Нужно приложение на этом компьютере: из браузера и телефона не получится.
# Modivi's file lies in «Загрузки» or a temporary folder; the button «Переложить в постоянное место» stands under it.
mcp-connect-place = Нейросеть будет запускать Modivi оттуда, где он лежит сейчас, а эту папку могут почистить. Сначала переложи его в постоянное место.
# macOS: opened right from the disk image, or not moved with Finder yet. The folder is called as Finder calls it.
mcp-connect-drag = Modivi открыт из временного места: потом нейросеть его там не найдёт. Перетащи Modivi в папку «Программы» и открой его оттуда.
mcp-claude = Claude
# «Install» is the button as Claude shows it on that page (in this language it has no translation of its own).
mcp-claude-about = Claude откроет страницу Modivi, нажми на ней «Install». Красное предупреждение он показывает у любого расширения из файла.
mcp-claude-connect = Подключить к Claude
mcp-chatgpt = ChatGPT
# «Подключить» is the button as ChatGPT shows it on that page. Codex is OpenAI's app for programmers, a part of the same one.
mcp-chatgpt-about = ChatGPT откроет страницу Modivi, нажми на ней «Подключить». Codex подключится вместе с ним.
# Under it, in the same card. «Modivi» there: the plugin in ChatGPT. In orange where Modivi has moved (`mcp-moved`).
mcp-chatgpt-again = Если Modivi там уже есть, сначала удали его, а потом подключи: иначе ChatGPT будет запускать Modivi из прежнего места.
mcp-chatgpt-connect = Подключить к ChatGPT
# Under the button. $app: Claude or ChatGPT.
mcp-connect-shown = Страница Modivi открыта в { $app }.
mcp-connect-none = Приложение { $app } на этом компьютере не нашлось.
mcp-connect-failed = Не удалось открыть страницу Modivi в { $app }.
mcp-other = Другое приложение
mcp-other-about = Любое, которое умеет подключать программы по MCP: LM Studio, Claude Code.
mcp-other-copy = Скопировать настройку
mcp-other-copied = Скопировано. Вставь её в настройки приложения.
mcp-connect-then = Потом напиши нейросети обычными словами, например: «Посмотри через Modivi, почему игра вылетает, и почини».
mcp-connect-age = У каждой нейросети свои правила возраста

# What the AI app shows on Modivi's page. The short one is cut after about 70 letters.
mcp-page = Твой Minecraft: Java Edition: моды, вылеты и настройки. Меняет что-нибудь, только если это разрешено в Modivi.
mcp-page-short = Моды, вылеты и настройки твоего Minecraft: Java Edition

## The question before an AI app decides by itself

mcp-alone-ask = Разрешить нейросети решать самой?
mcp-alone-does = Она будет ставить, обновлять и выключать моды и менять настройки сразу, без вопросов. Моды берутся только с Modrinth, старые файлы остаются в копиях.
mcp-alone-risk = Нейросеть может ошибиться или поверить чужому описанию мода. Удалять навсегда и менять миры она не сможет, а новый малоизвестный мод всё равно подождёт твоей кнопки.
mcp-alone-yes = Разрешить

## The window with the plan of an AI app. The player agrees to all of it or to nothing

# $n: how many changes.
mcp-plan = { $n ->
        [one] Нейросеть предлагает { $n } изменение
        [few] Нейросеть предлагает { $n } изменения
       *[many] Нейросеть предлагает { $n } изменений
    }
# While the plan is being worked out; then `mcp-plan` stands here.
mcp-plan-reads = Нейросеть предлагает изменения
mcp-plan-reading = Проверяю, что получится…
mcp-plan-back = Нейросеть просит вернуть как было
# Under the title. $app: the AI app as it calls itself, or `mcp-app`; $ago: «5 минут назад»; $game: «26.3, Fabric».
mcp-plan-from = { $app } · { $ago } · игра { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = Нейросеть
# Over what the AI app wrote, in quotes.
mcp-plan-words = Её слова, Modivi их не проверял:
mcp-plan-changed = Файлы игры успели измениться, поэтому план посчитан заново. Посмотри его ещё раз.
mcp-plan-yes = Применить
mcp-plan-no = Отказаться

# One change of the plan. $name: the mod, the pack, the loader or (copy) the world.
mcp-do = { $act ->
        [update] Обновить { $name }
        [older] Вернуть прежнюю версию { $name }
        [add] Поставить { $name }
        [on] Включить { $name }
        [off] Выключить { $name }
        [remove] Убрать { $name }
       *[copy] Скопировать мир «{ $name }»
    }
mcp-do-settings = Настройка мода «{ $name }»
mcp-do-options = Настройка игры
# Under it.
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
# $versions: `mcp-how-versions`, or the version alone.
mcp-how-modrinth = { $versions } · с Modrinth
# $place: «мирах «Остров», «Башня»» (worlds-place); $lost: the mod is switched off, or goes back to an older version;
# $n: how many worlds; $copy: their copies are to be made, or are there.
mcp-how-worlds = В { $place } есть его блоки или вещи, { $lost ->
        [off] без него они пропадут
       *[older] со старой версией часть их пропадёт
    }. { $copy ->
        [made] { $n ->
            [1] Сначала Modivi скопирует этот мир.
           *[other] Сначала Modivi скопирует эти миры.
        }
       *[there] { $n ->
            [1] Копия этого мира уже есть.
           *[other] Копии этих миров уже есть.
        }
    }

# Why the player is asked even where the AI app may decide by itself. The AI app is told the same.
mcp-wait-copy = Мир «{ $world }» скопировать не получится: { $why }
mcp-wait-room = Для копий миров не хватает { $lack }.
mcp-wait-unread = Файл «{ $name }» { $version } не удалось прочитать, поэтому неизвестно, подходит ли он к остальным модам.
# $loads: downloads on Modrinth; $days: how long it has been there.
mcp-wait-new = «{ $name }» — новый и малоизвестный мод: { $loads ->
        [one] { $loads } скачивание
        [few] { $loads } скачивания
       *[many] { $loads } скачиваний
    }, на Modrinth { $days ->
        [one] { $days } день
        [few] { $days } дня
       *[many] { $days } дней
    }.

# The task in «Ход работы».
mcp-task = { $n ->
        [one] План нейросети: { $n } изменение
        [few] План нейросети: { $n } изменения
       *[many] План нейросети: { $n } изменений
    }
mcp-task-back = Вернуть то, что меняла нейросеть
# In red at the bottom; the reason opens under it.
mcp-failed = План нейросети не получился, ничего не поменялось
mcp-failed-back = Вернуть изменения нейросети не получилось

## The card on the first page: what an AI app did by itself

mcp-did = { $n ->
        [one] Нейросеть сделала { $n } изменение
        [few] Нейросеть сделала { $n } изменения
       *[many] Нейросеть сделала { $n } изменений
    }
# $ago: «5 минут назад»; $why: what the AI app wrote.
mcp-did-words = { $ago } · её слова: «{ $why }»
# $names: the worlds, each in quotes.
mcp-did-copied = { $n ->
        [1] Сделана копия мира: { $names }
       *[other] Сделаны копии миров: { $names }
    }
mcp-did-fine = Modivi проверил игру после этого: проблем нет.
mcp-did-seen = Понятно
mcp-did-undo = Вернуть как было
# There were more such changes: opens «Что менял Modivi». $n: how many more.
mcp-did-more = и ещё { $n }
