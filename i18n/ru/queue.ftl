## The line above the page and «Ход работы» under it: what Modivi does with the files, one task after another

# The button at the end of the line: unfolds «Ход работы».
queue-more = Подробнее
# In the line of work and «Ход работы» while paused, and for a stopped task in «Готово».
queue-go-on = Продолжить
    .tip = Доделаю то, что не сделано, и докачаю начатое с того же места.
# The hint of «Пауза» (common-pause) there.
queue-pause-tip = Остановлю работу: скачанное сохранится, а продолжить можно в любой момент — докачаю с того же места.
# The game shown being read: at the start, «Проверить снова», another game picked.
queue-line-reading = Проверяю игру…
# A pack of mods (its file or its picture) being read before its question.
queue-line-pack = Смотрю, что в сборке модов…
# Files coming. $first, $second: their names; $n: how many more; $mb: how much of them is here (queue-line-mb).
queue-line-getting = Скачиваю { $first } · { $mb }
queue-line-getting-two = Скачиваю { $first } и { $second } · { $mb }
queue-line-getting-more = Скачиваю { $first } и ещё { $n } · { $mb }
# How much is here: $got and $size with their units («4,1 МБ»).
queue-line-mb = { $got } из { $size }
# After how much has come, while «Загрузка по частям» is on; .tip: why (hover, and for a screen reader).
queue-line-parts = по частям
    .tip = Включена «{ setup-parts }»: загрузки здесь замирали, поэтому файлы идут маленькими частями. Так медленнее, но доходит. Выключить можно в «{ setup-title }».
# A task with nothing to download (switching on or off, moving to the backup). $task: its name.
queue-line-doing = { $task }…
queue-line-checking = Проверяю, что получилось…
# The running task finishes the change in hand before the pause.
queue-line-pausing = Ставлю на паузу…
# Paused: the task held. $task: its name; in -mb, $mb: how much of it came (queue-line-mb).
queue-line-paused = На паузе: { $task }
queue-line-paused-mb = На паузе: { $task } · { $mb }
# The game is open: the files go in once it is closed. $task: what waits.
queue-line-game = Закрой игру — тогда закончу: { $task }
# The Minecraft launcher is open: a new game goes into its list once it is closed. $task: what waits.
queue-line-launcher = Закрой лаунчер Minecraft — тогда закончу: { $task }
queue-line-offline = Пропал интернет. Продолжу сам, когда появится
# Tasks waiting after the one being done.
queue-line-more = в очереди ещё { $n }
# Beside the line when «Играть» was pressed while work was in the queue.
queue-line-play = потом открою игру
# For a minute after a task went well. $task: its name.
queue-line-done = { $task } — готово
# The last task did not go whole: $n of its $total changes did not.
queue-line-failed = Не получилось: { $n } из { $total }
queue-line-decide = { $n ->
    [1] Одна задача ждёт твоего решения
   *[other] Ждут твоего решения: { $n }
}

## «Ход работы»
queue-title = Ход работы
queue-decide = Нужно решить
# $task: what is being done now.
queue-now = Сейчас: { $task }
# «Ход работы», over the task the pause holds. $task: its name.
queue-now-paused = На паузе: { $task }
# Beside it: what it did stays, the rest is not done (it can go on from «Готово»).
queue-cancel-rest = Отменить остальное
    .tip = Что уже встало — останется, остального делать не буду. Вернуть можно в «{ history-title }».
queue-next = Дальше
queue-done = Готово
queue-remove = Убрать из очереди
# For a screen reader: a button of «Ход работы» with the task it is for. $button: its words; $task: the task.
queue-button-named = { $button }: «{ $task }»
# Beside a file that broke off every time: turns «Загрузка по частям» on and tries again.
queue-parts = Качать по частям
# Under the files in «Ход работы» while «Загрузка по частям» is on: why the speed is what it is now.
queue-pace-finding = Подбираю размер частей под эту сеть.
queue-pace-small = Эта сеть обрывает длинные загрузки, поэтому файлы идут маленькими частями. Так медленнее, но доходит.
queue-pace-few = Сеть притормаживает, когда частей много сразу, поэтому их идёт меньше. Так медленнее, но доходит.
queue-pace-usual = Сеть работает как обычно: части крупные, скорость обычная.
queue-undo = Вернуть
queue-space = Место на диске
queue-stopped = остановлено
# A stopped task in «Готово» with work left. $n: the changes not done.
queue-stopped-left = остановлено, осталось { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }
# A task in another game than the one shown. $game: its name.
queue-in-game = в «{ $game }»
# Files of the task not begun yet.
queue-files-wait = и ещё { $n } { $n ->
    [one] файл ждёт
    [few] файла ждут
   *[many] файлов ждут
}
# A task with nothing to download: how many of its changes are done.
queue-steps = Сделано { $done } из { $total }
queue-old-stay = Пока новые версии не скачались, стоят старые: игра работает как раньше.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Поставить всё равно
    .tip = Поставлю новые файлы, хотя с ними есть эта проблема. Потом всё можно вернуть.
queue-hint = Можно ставить ещё: новое встанет в очередь. Всё можно вернуть в «{ history-title }».
# Under «Ход работы» while paused.
queue-paused-hint = На паузе ничего не теряется: скачанное останется, «{ queue-go-on }» докачает с того же места. Пока пауза, можно играть: старые версии на месте.

## A row in a list while its change is in the queue
queue-in-queue = В очереди
queue-getting-pct = Скачиваю, { $pct } %
queue-went = Готово
queue-not-got = Не вышло

## Closing Modivi before the work is done. $done of $total: the changes of the task being done; $more: tasks after it
queue-close = Ещё не всё поставлено
queue-close-state = Сделано { $done } из { $total }{ $more ->
    [0] .
   *[other] , и в очереди ещё { $more }.
}
queue-close-note = Если закрыть сейчас, готовое останется. Остальное Modivi предложит доставить, когда откроешь его снова.
# In place of queue-close-note, or under it, while a game put beside another one is not copied yet.
queue-close-beside = Новая игра ещё не скопирована. Если закрыть сейчас, она не появится: потом её нужно будет поставить рядом ещё раз. Старая игра не изменится.
# The same for a pack going in as an installation of its own that is not made yet.
queue-close-new = Новая установка ещё не появилась в лаунчере. Если закрыть сейчас, её не будет: сборку нужно будет поставить ещё раз.
queue-close-wait = Подождать
queue-close-now = Закрыть сейчас

## Work left from last time (Modivi closed or the computer off in the middle). $n: the changes left
queue-left = Прошлый раз не всё поставлено
queue-left-note = Осталось { $n } { $n ->
    [one] изменение
    [few] изменения
   *[many] изменений
}. Можно доставить сейчас.
queue-left-go = Доставить остальные
queue-left-no = Не надо
# In the same card, in place of queue-left-note and queue-left-go: an installation an earlier Modivi was asked for and never made. $name: its name.
queue-left-unmade = Установки «{ $name }» ещё нет: в прошлый раз Modivi закрыли раньше, чем он её сделал.
queue-left-make = Поставить
# A task in another game than the one shown, in «Ход работы». $task: its name; $game: that game.
queue-task-in = { $task } (для «{ $game }»)
# The line, for a task in another game than the one shown. $what: the line's words; $game: that game.
queue-line-in = { $what } (для «{ $game }»)
# For a minute after «Остановить». $task: its name.
queue-line-stopped = Остановлено: { $task }
# A server's task waits while the server runs. $task: what waits.
queue-line-server = Останови сервер — тогда закончу: { $task }

queue-journal-error = Изменения внесены, но журнал не удалось записать как обычно. Проверь копию в «{ history-title }».

## Worlds copied and put back. $world: the world's name; $mb: how much of all is done (queue-line-mb)
queue-line-copying = Копирую мир «{ $world }» · { $mb }
# The copies before the game moves to another version. $task: «Переход на Minecraft 26.4».
queue-line-copying-first = { $task }: копирую «{ $world }» · { $mb }
queue-line-putting = Возвращаю мир «{ $world }» · { $mb }
# Under the copies in «Ход работы», before a move.
queue-copies-first = Загрузчик и моды начну менять, только когда все копии готовы и проверены.
# The hint of «Пауза» while worlds are copied, and a line while it is on.
queue-pause-copies = Готовые копии сохранятся, а недоделанную потом начну сначала.
# The same two for a game put beside another one: its worlds, mods and settings are copied from there.
queue-copies-beside = Старая игра при этом не меняется: из неё только беру копии.
queue-pause-beside = Скопированное не сохранится: потом начну копировать сначала.
