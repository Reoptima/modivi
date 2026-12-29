# Texts of src/crash.rs: the crash detective. It reads the game's crash reports and logs (those stay in English,
# as the game wrote them) and says in plain words what happened and what to try.

## What the game was busy with when it broke: one word, shown as "Где сломалось: блок «Железная руда»".

crash-what-block = блок
crash-what-mob = моб
crash-what-item = предмет
# A texture or another file of the game, named by its path.
crash-what-picture = картинка

## When it happened

# A date and time: "2 ноября, 19:07". $day: the day of the month; $month: the month, 1 to 12; $time: "19:07".
crash-when = { $day } { $month ->
        [1] января
        [2] февраля
        [3] марта
        [4] апреля
        [5] мая
        [6] июня
        [7] июля
        [8] августа
        [9] сентября
        [10] октября
        [11] ноября
       *[12] декабря
    }, { $time }
# Crashes within one day: "2 ноября, 19:02–19:07". $from: a date and time (as crash-when); $to: only the time.
crash-span-day = { $from }–{ $to }
# Crashes over several days: "1 ноября, 20:29 — 2 ноября, 19:07". $from, $to: dates and times (as crash-when).
crash-span-days = { $from } — { $to }

## What to try. Each is a whole tip under the crash; some have a button next to them.
## $name: a mod's name. Memory is in whole GB: $now what the game may take, $pc what the computer has,
## $give what to set.

# The computer itself ran out of memory.
crash-pc-memory = Компьютеру не хватило [оперативной памяти](term-ram), и [Java](term-java) пришлось остановиться. Перед игрой закрой браузер и другие тяжёлые программы.
# The same, and the game is given too much. The button sets it to $give.
crash-pc-memory-too-much = Компьютеру не хватило [оперативной памяти](term-ram), и [Java](term-java) пришлось остановиться. Перед игрой закрой браузер и другие тяжёлые программы. И ещё игре выделено слишком много: { $now } ГБ из { $pc } ГБ компьютера. Лучше оставить ей { $give } ГБ.
# The game ran out of its memory. The button sets it to $give.
crash-memory-give = Игре не хватило [памяти](term-game-memory): ей можно было брать до { $now } ГБ. Дай ей { $give } ГБ — в компьютере { $pc } ГБ, другим программам хватит.
# The game ran out of its memory, and it already has as much as is safe.
crash-memory-max = Игре не хватило [памяти](term-game-memory), а дать ей больше { $now } ГБ не выйдет: в компьютере всего { $pc } ГБ. Помогут меньшая дальность прорисовки в настройках игры или меньше модов.
# The game ran out of its memory, and how much it has is unknown. «Установки», «Ещё», «Аргументы JVM» are the
# Minecraft Launcher's own words: use the ones it shows in this language. -Xmx6G stays as it is.
crash-memory-launcher = Игре не хватило [памяти](term-game-memory). Дай ей больше: в лаунчере Minecraft открой «Установки», выбери свою версию, нажми «Ещё» и в «[Аргументах JVM](term-jvm-args)» увеличь число после -Xmx (-Xmx6G — это 6 ГБ).
# The same, when the crash report says how much it had. $mb: in MB.
crash-memory-launcher-had = Игре не хватило [памяти](term-game-memory) (было до { $mb } МБ). Дай ей больше: в лаунчере Minecraft открой «Установки», выбери свою версию, нажми «Ещё» и в «[Аргументах JVM](term-jvm-args)» увеличь число после -Xmx (-Xmx6G — это 6 ГБ).
# The same two, for a game of another launcher, which keeps the memory in the game's own settings. $launcher:
# Prism Launcher or Modrinth App (names: they stay as they are). "Сборка" is what such a launcher plays (an instance).
crash-memory-other = Игре не хватило [памяти](term-game-memory). Дай ей больше: открой в { $launcher } настройки этой установки и увеличь там память.
crash-memory-other-had = Игре не хватило [памяти](term-game-memory) (было до { $mb } МБ). Дай ей больше: открой в { $launcher } настройки этой установки и увеличь там память.
# A mod needs a newer Java than the game runs on. $need, $have: Java versions (25, 21). The button shows other
# versions of the mod.
crash-java-mod = «{ $name }» сделан для более новой версии Minecraft: ему нужна [Java](term-java) { $need }, а игра работает на Java { $have }. Поставь его версию для своей игры.
crash-java-some = Какой-то мод сделан для более новой версии Minecraft: ему нужна [Java](term-java) { $need }, а игра работает на Java { $have }. Поставь моды для своей версии игры.
crash-java-newer = Какой-то мод сделан для более новой версии Minecraft, чем твоя. Поставь моды для своей версии игры.

# Code looked for a part of the game or of a mod and did not find it. $who: "named" (the mod $name looked) or
# "some" (it is not known which mod).
crash-missing-in-game = { $who ->
        [named] «{ $name }»
       *[some] Какой-то мод
    } ищет в самой игре то, чего в ней нет: он сделан для другой версии Minecraft. Поставь его версию для своей игры.
# $owner: the mod that should have it.
crash-missing-in-mod = { $who ->
        [named] «{ $name }»
       *[some] Какой-то мод
    } ищет в «{ $owner }» то, чего там нет: их версии не подходят друг к другу. Обнови оба — или верни прежнюю версию «{ $owner }», если недавно его обновлял.
# $part: a code name, as "dev.architectury.event".
crash-missing-mod = { $who ->
        [named] «{ $name }»
       *[some] Какой-то мод
    } ищет часть другого мода ({ $part }), а её нет. Скорее всего, нужен ещё один мод: на странице мода написано, что он требует.
crash-mixin = «{ $name }» не смог встроить свой код в игру. Так бывает, когда мод сделан для другой версии Minecraft или мешает другому моду. Обнови его — или выключи.
# The mod loader could not load this mod, and the report names nobody else. The button shows its other versions.
crash-loading = Мод «{ $name }» не загрузился, и игра остановилась. Так бывает, когда он сделан для другой версии Minecraft или в нём ошибка. Обнови его — или выключи.
# { space-title }: this program's page that shows what takes space (its button opens it).
crash-disk-full = На диске закончилось место, и игра не смогла записать файл. Освободи место: в разделе «{ space-title }» видно, что занимает больше всего.
# The game ran on the weaker of two graphics cards. $used, $better: their names. $os: "windows", "macos" or
# "linux". On Windows: $browse and $high are Windows' own words in its graphics settings, in its language
# (crash-browse, crash-high-performance); $java: "found" (a button copies the path of the game's Java) or
# "unknown". The macOS and Linux ways are not checked on a real computer.
crash-gpu = Игра шла на слабой видеокарте «{ $used }», хотя в компьютере есть сильнее — «{ $better }». { $os ->
    [windows] Включи её для Minecraft: в настройках графики Windows нажми «{ $browse }», { $java ->
            [found] выбери Java игры (путь можно скопировать кнопкой)
           *[unknown] выбери javaw.exe, которой запускается игра
        } и поставь «{ $high }».
    [macos] Чтобы игра шла на сильной, выключи автоматическое переключение графики в настройках аккумулятора macOS.
   *[other] Запусти игру на сильной: во многих лаунчерах для этого есть настройка, а без неё помогает переменная окружения DRI_PRIME=1 (с картой NVIDIA — команда prime-run).
}
# Words of Windows' graphics settings, as Windows names them in this language. They are shown in the language of
# Windows, which may not be the window's (`sys!`).
crash-browse = Обзор
crash-high-performance = Высокая производительность
# The graphics driver crashed.
crash-driver = Сломался драйвер видеокарты, а не сама игра. Чаще всего помогает поставить свежий драйвер с сайта производителя видеокарты.
# $vendor: who made the card: NVIDIA, AMD or Intel.
crash-driver-vendor = Сломался драйвер видеокарты, а не сама игра. Чаще всего помогает поставить свежий драйвер с сайта { $vendor }.
# The mod loader refused to start the game. «Моя игра» is this program's first page, with the problems.
crash-maximum = { $rule } или старее
crash-fabric-missing = Для { $owner } тогда не хватало { $target }.
crash-fabric-conflict = { $owner } и { $target } несовместимы. Тогда стояла версия { $found }.
crash-fabric-version = Для { $owner } требовался { $target }. Тогда стояла версия { $found }.
crash-fabric-unknown = { $name } — нет данных о включённой версии
crash-fabric-now = Сейчас в игре · { $list }
crash-startup = Загрузчик модов отказался запускать игру: каких-то модов не хватает или они не подходят друг к другу. Загляни на страницу «Моя игра» — там, скорее всего, уже есть кнопка, которая это исправит.
crash-shaders-not-it = Шейдеры ни при чём: игра вылетала и с ними, и без них.
# $names: the shader packs, each in quotes, joined: "«Photon», «BSL»". Said of a crash that went away.
crash-shaders-on = Во время вылета были включены шейдеры { $names }.
# The same, of a crash that still comes.
crash-shaders-try = Во время вылета были включены шейдеры { $names }. Попробуй другой шейдер или поиграй без шейдеров — если вылет пропадёт, дело в них.
# The mod most likely to blame was taken out since.
crash-suspect-gone = «{ $name }» с тех пор уже убран. Если вылет не повторяется — значит, дело было в нём.
# $then, $now: its version at the crash and now.
crash-suspect-updated = «{ $name }» с тех пор обновился (было { $then }, стало { $now }) — возможно, ошибку уже исправили.
crash-suspect-off = Выключи «{ $name }» и повтори те же действия в игре. Затем включи мод обратно и сравни результат.
# Several mods were at work when it broke, and nothing tells which one is to blame. $name: the first of them.
crash-suspect-several = По отчёту не видно, какой из этих модов виноват. Проверяй по одному, начни с «{ $name }»: выключи его, повтори те же действия в игре и включи обратно. Если без какого-то мода вылета нет, дело, скорее всего, в нём.
crash-no-suspect = По отчёту не видно, какой мод виноват. Если вылет повторяется — открой отчёт и покажи его тому, кто собирал моды, или автору мода.
# Only mods like Sodium or Fabric API, that almost every error passes through, are in the error.
crash-only-engine = В ошибке видны только моды, через которые проходит почти всё, — сами они виноваты редко. Если вылет повторяется, покажи отчёт автору одного из них.
# $name: a resource pack's file name.
crash-pack = Ещё можно на время выключить ресурспак «{ $name }»: он меняет то, на чём сломалась игра.
