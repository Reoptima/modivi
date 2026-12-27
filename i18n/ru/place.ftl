## Modivi in the Start menu of Windows, and where its own file lies (nowhere else is any of this shown). The part of
## «Настройки»: its title, what the menu has now, the program's file. $file: a path.
place-title = Modivi в меню «Пуск»
place-none = Сейчас Modivi открывается только из своего файла.
place-here = Modivi есть в меню «Пуск».
place-other = Ярлык в меню «Пуск» открывает другой файл: { $file }
place-file = Файл программы: { $file }

# The shortcut works now, but its file may be cleared away: it lies in Downloads, or in a temporary folder.
place-risk = Файл лежит в «Загрузках». Если их почистить, ярлык перестанет открываться.
place-risk-temp = Файл лежит во временной папке. Windows её чистит, и ярлык перестанет открываться.

## The buttons there. place-add is the button of the offer on the first page too.
place-add = Добавить в меню «Пуск»
    .tip = Modivi можно будет открывать и искать там же, где другие программы
place-mend = Исправить ярлык
place-move = Переложить в постоянное место
place-remove = Убрать из меню «Пуск»
    .tip = Уйдёт только ярлык. Сам Modivi останется на месте.

## The offer on the first page, once ever. $page, $part: «Настройки», «Игра и Modivi».
place-offer = Modivi можно открывать из меню «Пуск», как другие программы.
place-offer-no = Не надо
    .tip = Больше не предложу. Кнопка останется в «{ $page }» → «{ $part }».

## The question before the file moves. place-moves stands in place of the tick when there is nothing to choose.
## $folder: a path.
place-add-title = Добавить Modivi в меню «Пуск»?
place-move-title = Переложить Modivi?
place-why = Файл Modivi лежит в «Загрузках». Если их почистить, он пропадёт, и ярлык в меню «Пуск» перестанет открываться.
place-why-temp = Modivi открыт прямо из архива или временной папки. Windows её чистит, и ярлык перестал бы открываться.
place-tick = Переложить Modivi в постоянное место
place-moves = Modivi переедет в постоянное место
place-tick-text = Папка { $folder }. Моды, миры и настройки остаются там, где были, а обновляться Modivi будет как раньше.
# Another Modivi lies in that folder already. $there: its version, or "none" when it does not say; $version: of this one.
place-there = { $there ->
    [none] Там уже лежит другой Modivi. Если переложить, его место займёт этот, { $version }.
   *[other] Там уже лежит Modivi { $there }. Если переложить, его место займёт этот, { $version }.
}
# A box that is not ticked at first.
place-desktop = Ещё ярлык на рабочий стол
place-again = Modivi закроется и сам откроется с нового места. Старый файл уберётся, когда новый откроется.
place-pinned = Значок на панели задач закреплён за старым файлом. После переезда закрепи его заново.
place-stays = Файл останется в «Загрузках». Не удаляй его, пока пользуешься Modivi.
# On hover, while the button waits.
place-busy = { world_trim-busy }

# Its buttons: only the shortcut; the file and the shortcut; only the file.
place-go = Добавить
place-go-both = Переложить и добавить
place-go-move = Переложить
# In place of the buttons, while the program is copied and opened from there.
place-moving = Перекладываю и открываю с нового места…

## When it did not work. The two "error" ones are its reason, under «Подробности».
place-failed = Не получилось переложить Modivi. Он остался на прежнем месте, ничего не поменялось.
place-error-copy = Копия файла получилась не такой, как сам файл
place-error-start = Modivi с нового места не открылся
place-failed-menu = Не получилось поменять ярлык в меню «Пуск»

## Messages afterwards.
place-done = Modivi теперь в меню «Пуск».
place-done-both = Modivi переехал и теперь есть в меню «Пуск».
