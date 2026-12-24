# Texts of src/screens/wait.rs: «Жду новую версию игры»: the mods waited for before a move to a newer Minecraft.

## Pieces of the lines below
# The end of a short list: "Sodium, Iris и Lithium". $names: all but the last, already joined.
wait-and = { $names } и { $last }
# Two whole sentences after each other.
wait-sentences = { $first } { $then }
# When Modrinth was last asked. $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
wait-looked = { $days ->
        [0] Смотрел сегодня в { $time }.
        [1] Смотрел вчера в { $time }.
       *[other] Смотрел { $when }.
    }
# $n of $all mods are ready for the new version.
wait-count = { $n ->
        [one] Готов { $n } мод
        [few] Готовы { $n } мода
       *[many] Готовы { $n } модов
    } из { $all }.

## The card on «Новая версия игры». $version: the new game version.
wait-page = Подождать моды
    .about = Отметишь моды, без которых не перейдёшь, а на «{ main-nav-home }» будет видно, какие из них уже вышли для { $version }.
    .go = Жду { $version }…
# There is no newer version of the game yet.
wait-page-next = Подождать следующую версию
    .about = Когда выйдет новая версия Minecraft, на «{ main-nav-home }» будет видно, какие моды для неё готовы.
    .go = Жду следующую
# $n: how many mods are waited for.
wait-page-waiting = Ждём { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }
# $names: the mods; more sentences follow.
wait-page-names = { $names }.
wait-who = Кого ждать…
wait-stop = Больше не ждать

## The window where the mods are ticked. $version: the new game version.
wait-choose = Ждать Minecraft { $version }
    .about = Отметь моды, без которых не перейдёшь. Когда для { $version } выйдут все отмеченные, на «{ main-nav-home }» появится кнопка перехода.
    .ok = Ждать
# $n of $all mods.
wait-choose-ready = { $n ->
        [one] Уже готов { $n } мод
        [few] Уже готовы { $n } мода
       *[many] Уже готовы { $n } модов
    } из { $all }
# Over the list of mods.
wait-choose-list = Ещё не готовы
# Under a mod's name: why it matters, or what is known. $place: worlds, as worlds-place says them.
wait-choose-risk = Без него пропадут вещи в { $place }
# The mod is out for the new version, but not what it needs. $needs: that library's (or mod's) name.
wait-choose-held = Сам уже вышел, но ему { $kind ->
        [library] нужна библиотека { $needs }, а её
       *[mod] нужен мод { $needs }, а его
    } ещё нет
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Сам уже вышел, но пока не работает вместе с { $needs }
wait-choose-stale = Не обновлялся больше года, может и не выйти
# $ago: "14 дней назад".
wait-choose-updated = Обновлялся { $ago }
wait-choose-not-yet = Версии под неё ещё нет
wait-choose-libraries = Библиотеки отмечать не нужно: мод считаю готовым, когда вышли и нужные ему библиотеки.
# $n: how many; $names: their names.
wait-choose-unknown = { $n ->
        [1] Мод { $names } не с Modrinth, про него узнать не могу. Посмотри у автора.
       *[other] Моды { $names } не с Modrinth, про них узнать не могу. Посмотри у авторов.
    }
# $loader: Fabric, Quilt, NeoForge or Forge.
wait-choose-net = Пока ждёшь, Modivi раз в день спрашивает у Modrinth и { $loader }, что вышло.

## The row on the first page. $version: the game version waited for.
wait-home = Ждём Minecraft { $version }
# No newer version is out yet. $version: the newest one, which the player has.
wait-home-next = Ждём следующую версию Minecraft
    .text = Самая новая сейчас { $version }, она у тебя и стоит. Выйдет следующая — покажу, какие моды для неё готовы.
wait-home-ready = Для Minecraft { $version } вышли все моды, которых ты ждёшь
# Mods that are not out and were not waited for. $n: how many; $names: their names.
wait-home-off = { $n ->
        [1] { $names } ещё не вышел: при переходе он выключится.
       *[other] { $names } ещё не вышли: при переходе они выключатся.
    }
wait-home-asking = Узнаю, что уже вышло…
wait-home-silent = Пока не получилось узнать, что вышло. Попробую ещё раз позже.
# $loader: Fabric, Quilt, NeoForge or Forge.
wait-home-loader = { $loader } для неё ещё не вышел, без него моды не работают.
wait-home-newer = Уже вышла { $version }, и моды могут выходить сразу под неё.
# The last mod waited for is out, but not what it needs ($needs).
wait-home-held = Остался { $name }: сам он вышел, а { $kind ->
        [library] его библиотека { $needs }
       *[mod] нужный ему мод { $needs }
    } ещё нет.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Остался { $name }: сам он вышел, но пока не работает вместе с { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Новые версии вышли, осталось проверить сами файлы.
# $came: the mods out by now, $n: how many; $rest: the ones still waited for.
wait-home-part = { $n ->
        [1] { $came } уже вышел.
       *[other] { $came } уже вышли.
    } Ждём ещё { $rest }.
wait-home-names = Ждём { $names }.
# The answer is a few days old. $ago: "5 дней назад"; $site: who does not answer since ("Modrinth"; none: there is no connection).
wait-home-old = { $site ->
        [none] Так было { $ago }: с тех пор узнать не получается, нет связи.
       *[other] Так было { $ago }: с тех пор { $site } не отвечает.
    }
# Buttons: to wait for a newer version instead; how to move a game that another program moves.
wait-newer = Ждать { $version }
wait-how = Как перейти

## A game put beside another one: mods not out for its version, to be put in later. $version: the game's version
# $n: how many.
wait-absent = { $n ->
        [one] Ждём ещё { $n } мод для { $version }
        [few] Ждём ещё { $n } мода для { $version }
       *[many] Ждём ещё { $n } модов для { $version }
    }
    .about = { $names }. Выйдут — поставишь их отсюда.
# Some are out. $names: which.
wait-put = Для { $version } вышли: { $names }
    .ok = Поставить
# The window about them.
wait-missing = Этих модов не было для { $version }, когда ставилась игра. Когда выйдут, на «{ main-nav-home }» появится кнопка «{ wait-put.ok }».
# $name: a mod.
wait-missing-out = { $name }: уже вышел
