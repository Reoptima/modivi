# Texts of src/world_share.rs: a world with its mods, and its window.

## Putting in a world with its mods
# A line of the log once it is in. $world: its name in the game.
world_share-put = Мир «{ $world }» на месте
# The same when programs in it were left out. $n: how many.
world_share-put-skipped = Мир «{ $world }» на месте. Пропущено программ: { $n } — миру { $n ->
        [1] она не нужна
       *[other] они не нужны
    }.
# Shown after "Не получилось: ", so a small letter first.
world_share-odd = с файлом мира что-то не так, ставить его не стану

## A world with its mods: an .mrpack with the world inside, under overrides/saves/. «Одиночная игра»: the game's own
## button in this language (menu.singleplayer).
# The window.
# The same name on the card of the side «Отдать» of the sharing window, and in Ctrl+K.
world_share-title = Мир вместе с модами
world_share-about = Моды с Modrinth положу ссылками — у получателя они скачаются сами. Остальные моды и сам мир будут внутри файла.
world_share-none = Миров пока нет: сначала поиграй в «Одиночной игре».
# A world's size while it is being measured.
world_share-measuring = считаю размер…
# $n: how many mods go in.
world_share-mods = Моды этого мира и то, что им нужно: { $n }
world_share-mods-all = Все твои включённые моды: { $n }
world_share-unknown = Этот мир не запомнил, с какими модами в нём играли, поэтому положу все твои включённые моды.
world_share-all = Положить и остальные мои включённые моды
    .tip = Миникарта, моды для скорости и прочее: без них в мир зайти можно, но играть привычнее с ними.
# $n: how many; $names: which. The world was played with them, but they are not switched on here.
world_share-lacking = В этом мире играли и с этими модами, но у тебя их сейчас нет или они выключены, поэтому в файл они не попадут ({ $n }): { $names }.
world_share-running = Если этот мир сейчас открыт в игре, выйди из него в главное меню: открытый мир игра всё время меняет.
world_share-save = Сохранить в «Загрузки»
# $done, $total: sizes ("120 МБ").
world_share-saving = Сохраняю: { $done } из { $total }
# $file: the file's name.
world_share-saved = Готово: «{ $file }» в «Загрузках».
world_share-send = Отправь этот файл как любой другой: в чате или на флешке. Получатель выберет его в Modivi, в «{ sharing-take }», или перетащит в окно. Мир появится у него в «Одиночной игре», а моды Modivi поставит, когда он отметит их галочками.
world_share-show = Показать файл
# $error: what went wrong.
world_share-failed = Не получилось сохранить мир: { $error }
# Shown after "Не получилось сохранить мир: ", so a small letter first. $os: "windows", where the game's lock
# on the world tells it is open; elsewhere only whether the game runs can be seen.
world_share-open = { $os ->
    [windows] он сейчас открыт в игре. Выйди из него в главное меню и попробуй снова.
   *[other] { copies-game-open }
}
world_share-gone = этого мира больше нет в папке игры.
# $name: a link (a shortcut of the system to another folder) inside the world's folder.
world_share-link = в папке мира есть ссылка на другое место: «{ $name }». Такой мир целиком не взять.
# The file's name, without ".mrpack": no / \ : * ? " < > | in it. $world: the world's folder; $time: date and time.
world_share-file = Мир { $world } { $time }
# What the file says it is, to whoever opens it (Prism and the Modrinth App show it too). $world: the world.
world_share-summary = Мир «{ $world }» с модами. Сделано в Modivi
