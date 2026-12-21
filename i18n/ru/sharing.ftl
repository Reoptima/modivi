# Texts of src/sharing.rs: the windows of «Поделиться сборкой»: a pack as a file, as a picture, over Wi-Fi, and taking one in.

## Sharing over Wi-Fi: the window of the one who looks
sharing-take-title = Сборки модов рядом
sharing-take-looking = Ищу сборки в твоей сети Wi-Fi…
# Tips when nothing is found: a line each.
sharing-take-none = Пока никого. Проверь:
sharing-take-none-shared = на другом компьютере нажали «Поделиться по Wi-Fi», и там виден код;
sharing-take-none-network = вы в одной сети Wi-Fi, и она не гостевая;
sharing-take-none-allowed = если там спрашивали, можно ли Modivi пользоваться сетью, — это нужно было разрешить.
sharing-take-found = Сверь код с экраном того компьютера и нажми «Взять».
# $theirs: the pack's game version; $mine: the player's.
sharing-take-other-game = Эта сборка для Minecraft { $theirs }, а у тебя { $mine }.
sharing-take-get = Взять
# $why: one of the three below, or what the computer said.
sharing-take-failed = Не получилось взять сборку: { $why }
sharing-take-unreachable = тот компьютер не отвечает. Может, окно раздачи там уже закрыто? Попробуй ещё раз.
sharing-take-cut = связь оборвалась. Попробуй ещё раз.
sharing-take-too-big = сборка слишком большая.
# On a pack's card while its list comes.
sharing-take-listing = Получаю список…
# A card on the side «Взять чужую» when a pack over Wi-Fi is half taken. $done, $total: files.
sharing-take-unfinished = Не доделано: сборка по Wi-Fi, получено файлов { $done } из { $total }.
# A reason, after "Не получилось взять сборку: ". $file: the file's name.
sharing-take-wrong = файл «{ $file }» пришёл не таким, как в списке.
# In the question before putting in a pack taken over Wi-Fi.
sharing-get-from-friend = Файлы придут прямо с другого компьютера — интернет для этого не нужен.

## A pack's picture: the window with it, and the words in it
# Over the picture, in it. $mc: the game version.
sharing-picture-name = Сборка модов для Minecraft { $mc }
# Under it, joined by commas; one with none is left out. $n: how many.
sharing-picture-mods = { $n ->
        [one] { $n } мод
        [few] { $n } мода
       *[many] { $n } модов
    }
sharing-picture-packs = { $n ->
        [one] { $n } ресурспак
        [few] { $n } ресурспака
       *[many] { $n } ресурспаков
    }
sharing-picture-shaders = { $n ->
        [one] { $n } шейдер
        [few] { $n } шейдера
       *[many] { $n } шейдеров
    }
# Small, in the picture itself: for whoever gets it.
sharing-picture-how = Скопируй эту картинку и нажми в Modivi «{ sharing-take-paste }» или { $keys } — и у тебя будет такая же сборка.
# Under the picture: files that cannot go in. $n: how many; $names: their names.
sharing-picture-left = { $n ->
        [1] Не поместился в картинку — его нет на Modrinth: { $names }. Такой файл можно передать только файлом сборки.
       *[other] Не поместились в картинку — их нет на Modrinth ({ $n }): { $names }. Такие файлы можно передать только файлом сборки.
    }
sharing-picture-copy = Скопировать картинку
sharing-picture-save = Сохранить в «Загрузки»
# Said after "Скопировать картинку".
sharing-picture-copied = Картинка скопирована — вставь её в чат ({ $keys })
# $file: the file's name.
sharing-picture-saved = Картинка сохранена: { $file }
# $error: what went wrong.
sharing-picture-save-failed = Не получилось сохранить картинку: { $error }
# These two start with the words of a failure (ui-failed-start), so they are shown as one.
sharing-picture-too-big = Не получилось сделать картинку: столько файлов в одну не помещается. Сохрани лучше файл сборки.
sharing-picture-empty = Не получилось сделать картинку: ни одного выбранного файла нет на Modrinth.

## Importing a pack
sharing-import-failed = Не получилось открыть сборку: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = этот файл не картинка, или его не получается открыть
# $name: the pack's name. .nothing: there is nothing to add; .pick: there is.
sharing-import = Поставить сборку модов «{ $name }»?
    .ok = Поставить
    .nothing = Ставить нечего: всё из этой сборки у тебя уже есть.
    .pick = Отметь, что взять. Твои моды, которых нет в сборке, останутся на месте.

## Putting in a world with its mods
# The question's title. $world: the world's name. .alone: a world without mods (a map from a site, in a .zip).
sharing-world-import = Поставить мир «{ $world }» с модами?
    .alone = Поставить мир «{ $world }»?

## Sharing a pack of mods
# The same name on its tile in «Ещё» and in Ctrl+K.
sharing-title = Поделиться сборкой модов
# Under the page's title; the same line is on its card in «Ещё».
sharing-about = Отдать свою сборку модов файлом, картинкой или по Wi-Fi — или взять чужую.
# The two sides of the window: giving one's own pack away, and taking someone else's.
sharing-give = Отдать свою
sharing-take = Взять чужую
# A pack as a picture to paste into a chat: the easiest way, so it comes first.
sharing-picture = Картинка сборки модов
sharing-picture-hint = Проще всего: скопирую картинку — вставь её в чат. Тому, кто её получит, хватит скопировать её и нажать в Modivi «{ sharing-take-paste }» или { $keys }. В картинку попадает только то, что есть на Modrinth.
sharing-picture-make = Сделать картинку
# Sharing over Wi-Fi with a computer nearby.
sharing-wifi = По Wi-Fi — на компьютер рядом
sharing-wifi-hint = Если вы в одной сети Wi-Fi. Передаётся всё, даже моды не с Modrinth. На том компьютере откроют «Взять чужую» и «По Wi-Fi».
sharing-wifi-start = Поделиться по Wi-Fi
sharing-file = Файл сборки модов
sharing-file-hint = Тому, кто получит этот файл, достаточно выбрать его в Modivi, в «{ sharing-take }», или перетащить в окно — и у него будут те же моды, ресурспаки и шейдеры. Файл откроется и в Prism, и в Modrinth App.
sharing-save = Сохранить всё в «Загрузки»
sharing-pick = Выбрать, что положить…
    .tip = Убрать то, чем не хочешь делиться, или взять только нужное
sharing-list = Список текстом
sharing-list-hint = Названия и ссылки — чтобы отправить в чат.
sharing-copy = Скопировать список
# Said after the button "Скопировать список".
sharing-copied = Список скопирован — вставь его в чат
sharing-server = Моды для сервера
sharing-server-hint = Сложу в отдельную папку только то, что нужно серверу (без миникарт, шейдеров и прочего «для глаз») и напишу, какой Fabric туда поставить.
sharing-server-make = Собрать моды для сервера
# Under the button: for a server on this very computer there is a page of its own.
sharing-server-own = Сервер на этом компьютере? Открой «{ own_server-title }»
    .tip = Там Modivi сам сверит моды сервера с твоими и поправит их
# $folder: the folder's name.
sharing-server-done = Моды для сервера собраны: { $folder }
# $error: what went wrong.
sharing-server-failed = Не получилось собрать моды для сервера: { $error }
# The side "Взять чужую": three ways to get someone else's pack.
sharing-take-wifi = По Wi-Fi
sharing-take-wifi-hint = Если компьютер со сборкой рядом, в той же сети Wi-Fi, и на нём уже нажали «Поделиться по Wi-Fi».
sharing-take-wifi-find = Найти сборки модов рядом
sharing-take-picture = Картинкой
sharing-take-picture-hint = Скопируй картинку сборки из чата и нажми «{ sharing-take-paste }» (или { $keys }). Картинку в файле выбери кнопкой или перетащи в это окно.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Вставить картинку
    .tip = Возьму картинку, которую ты скопировал, как по { $keys }, и покажу, что в этой сборке.
sharing-take-picture-choose = Выбрать картинку…
sharing-take-file = Файлом
sharing-take-file-hint = Файл сборки (.mrpack) выбери кнопкой или перетащи в это окно. Сначала покажу, что изменится, и только потом спрошу.
sharing-take-file-choose = Выбрать файл сборки модов…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Откроется окно выбора файла, сразу в «Загрузках». Выбрать можно и в любой другой папке.
sharing-pack-saving = Сохраняю сборку…
# $file: the file's name.
sharing-pack-saved = Сборка сохранена: { $file }
# $error: what went wrong.
sharing-pack-failed = Не получилось сохранить сборку: { $error }

## A world with its mods: an .mrpack with the world inside, under overrides/saves/. «Одиночная игра»: the game's own
## button in this language (menu.singleplayer).
sharing-world-card-hint = Один файл: твой мир и моды, с которыми в нём играли.
sharing-world-card-button = Выбрать мир
# On the side "Взять".
sharing-world-take = Мир с модами
sharing-world-take-hint = Файл мира (.mrpack или .zip) выбери кнопкой или перетащи в это окно. Мир появится в «Одиночной игре» рядом с твоими, твои миры останутся как есть.
sharing-world-take-choose = Выбрать файл мира…

## Taking a pack over Wi-Fi: the window with how far it has got
sharing-get-title = Беру сборку модов по Wi-Fi
# The four steps, in a row.
sharing-get-step-list = Список
sharing-get-step-files = Файлы
sharing-get-step-put = По местам
sharing-get-step-check = Проверка
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: пройдено
sharing-get-step-now = { $step }: сейчас
# On the bar. $done, $total: files; $size, $all: how much.
sharing-get-files = Получено файлов: { $done } из { $total } ({ $size } из { $all })
# $file: the file coming now.
sharing-get-now = Сейчас: { $file }
sharing-get-waiting = Того компьютера сейчас не видно. Жду, когда на нём снова откроют раздачу по Wi-Fi, — всё полученное сохранится.
sharing-get-later = Можно закрыть окно и даже Modivi: в следующий раз продолжу с того же места.
# After a restart. $done, $total: files.
sharing-get-paused = Не доделано: получено файлов { $done } из { $total }. Продолжить? На том компьютере нужно снова открыть раздачу по Wi-Fi.
sharing-get-putting = Ставлю файлы на место…
# The check after putting in. $n: how many files.
sharing-get-done = Готово! Все файлы на месте: { $n }.
# $n: how many are not in place; $names: their names.
sharing-get-missing = Не на месте файлов: { $n } — { $names }. Можно попробовать ещё раз.
sharing-get-continue = Продолжить
sharing-get-cancel = Отменить совсем

## Sharing over Wi-Fi: the window of the one who shares
sharing-give-title = Делюсь по Wi-Fi
# Over the big code.
sharing-give-code = Код сборки модов
# The names are those of the window: «Ещё» in the side menu, «Поделиться сборкой», «Взять чужую», «По Wi-Fi». $code: the code.
sharing-give-how = На другом компьютере открой Modivi, «{ main-nav-more }», «{ sharing-title }», вкладку «{ sharing-take }» и «{ sharing-take-wifi }». Там будет эта сборка с кодом { $code }.
sharing-give-waiting = Жду, когда сборку возьмут…
# $n: how many files were taken; $size: how much that is.
sharing-give-served = Отдано файлов: { $n } ({ $size }).
# $os: "windows", "macos" or "linux"; $allow: the button of Windows' window (sharing-allow-access), in the
# language of Windows.
sharing-give-firewall = { $os ->
    [windows] Windows может спросить, можно ли Modivi пользоваться сетью. Нажми «{ $allow }» — иначе с других компьютеров тебя не увидят.
    [macos] macOS может спросить, разрешить ли Modivi входящие подключения. Разреши — иначе с других компьютеров тебя не увидят.
   *[other] Если на компьютере включён брандмауэр, разреши в нём Modivi входящие подключения — иначе с других компьютеров тебя не увидят.
}
# Buttons of Windows' own window that asks about the network, as Windows names them in this language. They are
# shown in the language of Windows, which may not be the window's (`sys!`).
sharing-allow-access = Разрешить доступ
sharing-cancel = Отмена
sharing-give-trouble = Тебя не видно с другого компьютера?
# $os as above; $cancel: the other button of Windows' window (sharing-cancel), in the language of Windows.
sharing-give-trouble-text = { $os ->
    [windows] Проверь, что вы в одной сети Wi-Fi и она не гостевая. Если Windows спрашивала про сеть и там нажали «{ $cancel }», разреши Modivi сеть в настройках Windows: найди Modivi в списке и поставь обе галочки. Для этого нужны права администратора этого компьютера.
    [macos] Проверь, что вы в одной сети Wi-Fi и она не гостевая. Если macOS спрашивала про сеть и подключения запретили, разреши их Modivi в настройках брандмауэра macOS. Для этого нужны права администратора этого компьютера.
   *[other] Проверь, что вы в одной сети Wi-Fi и она не гостевая. Если на компьютере включён брандмауэр (например, ufw или firewalld), разреши в нём Modivi входящие подключения.
}
sharing-give-settings = Открыть настройки Windows
sharing-give-stopped = Раздача по Wi-Fi закончилась: 15 минут никто не брал сборку.
# $error: what went wrong.
sharing-give-failed = Не получилось начать раздачу по Wi-Fi: { $error }
# After a restart, when Modivi was closed while sharing.
sharing-give-resume-title = Шла раздача сборки по Wi-Fi
sharing-give-resume = Modivi закрылся, пока шла раздача сборки. Поделиться снова, чтобы её смогли взять до конца?
sharing-give-resume-ok = Поделиться снова
sharing-give-resume-no = Не нужно

## What goes into a shared pack
sharing-pick-title = Что положить в сборку модов
sharing-pick-hint = Сними галочки с того, чем не хочешь делиться, — или нажми «Снять всё» и отметь только нужное. То, без чего отмеченные моды не запустятся, я положу сам.
# The search field, grey while empty.
sharing-pick-find = Найти…
# Headings of the lists. $n: how many in the list.
sharing-pick-mods = Моды ({ $n })
sharing-pick-libraries = Библиотеки ({ $n })
sharing-pick-packs = Ресурспаки ({ $n })
sharing-pick-shaders = Шейдеры ({ $n })
# Next to a tick that cannot be taken off. $name: the mod that needs it.
sharing-pick-needed = нужен для «{ $name }»
# Next to a mod Modrinth does not know: whoever takes it gets it unticked.
sharing-pick-strange = не с Modrinth: придёт без галочки
# The same when the ticks are for a picture: such a mod cannot go into one.
sharing-pick-strange-picture = не с Modrinth: в картинку не войдёт
# Under the ways to give a pack (and in the window that gives a world), when it has mods Modrinth does not know. $n: how
# many; $names: some of them.
sharing-strangers = Не с Modrinth: { $names }. { $n ->
    [one] Этот мод придёт
   *[other] Эти моды придут
} без галочки, и получатель сам решит, ставить ли { $n ->
    [one] его
   *[other] их
}.
# $n: how many files go in.
sharing-pick-save = Сохранить в «Загрузки» ({ $n })
# The same button when the ticks are for a picture. $n: how many files go in.
sharing-pick-picture = Сделать картинку ({ $n })
# The same button when the ticks are for Wi-Fi. $n: how many files go in.
sharing-pick-wifi = Поделиться по Wi-Fi ({ $n })

## A pack as an installation of its own (share/view.rs): why the question advises it, and its name
# $theirs: the pack's game (version and loader); $mine: the game shown.
sharing-way-why-game = Сборка сделана для «{ $theirs }», а у тебя «{ $mine }»: поэтому отдельной установкой. Твоя игра и её миры не изменятся.
# $game: the game shown.
sharing-way-why-mods = В «{ $game }» уже есть свои моды, а сборку собирали без них: поэтому отдельной установкой.
# The new installation's name at first. $name: the pack's; $mc: its game version.
sharing-way-name = { $name } { $mc }
# The title of the system's window for «Другая папка…».
sharing-way-pick = Где сделать папку новой установки

sharing-get-blocked = Антивирус не пропустил файлов: { $n }. Я не буду брать их снова.

sharing-changed-pack = Если сборка изменилась, отмени получение и выбери её заново.
