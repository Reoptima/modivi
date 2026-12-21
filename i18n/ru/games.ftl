## «Какую установку показать» (screens/games.rs): the window to pick the installation shown

games-title = Какую установку показать
games-about = Modivi проверяет и меняет моды той установки, что показана. Пока в одну что-то ставится, можно смотреть другую.
games-find = Найти установку
# Under the list while the search narrows it.
games-shown-n = Показано { $n } из { $total }
# Under the official launcher's heading, when it has several versions or an installation with a folder of its own.
games-shared = Версии в папке .minecraft делят моды и миры. У установки со своей папкой — свои моды, настройки и миры.
# The game shown: how many mods it has.
games-mods = { $n } { $n ->
    [one] мод
    [few] мода
   *[many] модов
}
# $ago: «2 дня назад», «только что».
games-played = играли { $ago }
games-never = не запускали
games-shown = показана
games-show = Показать
games-missing = Нет нужной установки? Modivi видит установки лаунчера Minecraft, Prism Launcher, Modrinth App, CurseForge App и ATLauncher.
games-again = Поискать установки снова
# The hint of the game's name above «Играть».
games-pick = Сменить установку
games-official = Лаунчер Minecraft
# An installation of the Minecraft launcher with a game folder of its own, under its name. $what: its version and loader.
games-own = { $what } · своя папка

# A game's work in the queue, under its name. $pct: how far the running task is; $n: tasks waiting.
games-working = ставится, { $pct } %{ $n ->
    [0] {""}
   *[other] {" "}· ещё { $n } в очереди
}
games-waiting = в очереди: { $n }
# What a game is, put together: $what (its version), $mods (games-mods), $played (games-played or games-never).
games-about-what = { $what } · { $played }
games-about-mods = { $mods } · { $played }
games-about-all = { $what } · { $mods } · { $played }
# A game's row for a screen reader. $game: its name.
games-show-named = Показать «{ $game }»
games-shown-named = «{ $game }» показана
# Its description for a screen reader, with its work in the queue. $about: games-about-…; $work: games-working or games-waiting.
games-about-work = { $about }. { $work }

# The two buttons beside an installation with a folder of its own. $game: its name.
games-open-folder = Открыть папку «{ $game }»
games-remove = Убрать установку «{ $game }»
# The question before it is taken away. $name: its name.
games-remove-title = Убрать установку «{ $name }»?
games-remove-ok = Убрать установку
games-remove-launcher = Установка «{ $name }» уйдёт из лаунчера Minecraft.
games-remove-folder = Её папка — моды, настройки и миры — переедет в копии Modivi. Ничего не удаляется: вернуть установку можно в «{ history-title }».
games-remove-forever = Удалить копию насовсем можно потом в разделе «{ space-title }».
# The folder that goes into the copies, whole. $path: its full path.
games-remove-path = Папка: { $path }
