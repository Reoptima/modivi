# Texts of src/windows.rs: the windows over the page (questions before changes, the note after them, screenshots).

## Buttons several windows have
# Undo a change: a button in the toast and in the question before it.
windows-undo = Вернуть
# Small buttons over a list of ticks.
windows-tick-all = Отметить всё
windows-untick-all = Снять всё

## The note at the bottom after a change (it goes away by itself)
windows-toast-done = Готово
# Several changes, none failed. $n: how many.
windows-toast-done-n = Готово: { $n } { $n ->
        [one] изменение
        [few] изменения
       *[many] изменений
    }
# Several changes, one failed. $line: the line about the failure; $n: how many changes in all.
windows-toast-failed = { $line } (всего изменений: { $n })
# The button that undoes the change just made by undoing (instead of "Вернуть").
windows-toast-cancel = Отменить
windows-toast-undo-tip = Вернуть как было: файлы ждут в резервной копии
windows-toast-hide = Скрыть

## The question before undoing
windows-undo-title = Вернуть как было?
# Undoing what the note at the bottom just told.
windows-undo-toast-note = Всё, что появилось после этого изменения, не удалится — оно уйдёт в резервную копию.

## The question before a change (updates and the like)
# Over the list of what is new in a version.
windows-news = Что нового:
# For a screen reader: the arrow that unfolds what is new in an update. $name: its line.
windows-news-of = Что нового: { $name }
# Under a mod in such a list: unfolds what is new in it.
windows-news-fold = Что нового
# The title of a warning box.
windows-careful = Осторожно
windows-peek-waiting = Проверяю, не сломается ли что-нибудь после обновления…
# $error: what went wrong.
windows-peek-failed = Проверить, что сломается, не получилось: { $error }
windows-peek-fine = Проверил: по тому, что пишут сами моды, после обновления ничего не сломается.
windows-peek-breaks = Так написано в самих новых версиях: с тем, что у тебя стоит, игра не запустится.
# $problem: one problem, as the list of problems says it.
windows-peek-after = После обновления: { $problem }
# $name: the mod.
windows-peek-update-too = Обновить заодно «{ $name }»
windows-peek-hold = Пока не обновлять «{ $name }»
    .tip = Сниму галочку. Обновишь позже, когда выйдут подходящие версии остальных модов
# $errors: what went wrong, several joined.
windows-peek-unread = Не все новые версии удалось прочитать: { $errors }
# A list that opens: what stays as it is. $n: how many things.
windows-kept = Оставлю как есть ({ $n })
# Under a game switch.
windows-close-launcher = Перед этим закрой игру и лаунчер Minecraft.
windows-close-game = Игра сейчас открыта: всё встанет, когда закроешь её. Если что-то пойдёт не так — всё можно вернуть в окне «{ history-title }».
# The same while the game is closed: only the way back.
windows-back-anytime = Если что-то пойдёт не так — всё можно вернуть в окне «{ history-title }».
# The same, for a change in a server's folder («Свой сервер»).
windows-close-server = Перед этим останови сервер. Если что-то пойдёт не так — всё можно вернуть в окне «{ history-title }» этого сервера.
# The main button with how many ticks are on. $ok: its word ("Обновить"); $n: how many.
windows-ok-count = { $ok } ({ $n })

## Mods Modrinth does not know were ticked: one question for them all, its main button on after a few seconds
# $n: how many such mods are ticked; their names are listed under .text.
windows-strange = { $n ->
    [one] Поставить мод не с Modrinth?
   *[other] Поставить моды не с Modrinth?
}
    .ok = Поставить
    .wait = Подожди пару секунд и прочти, что тут написано
    .text = Мод — это программа: в игре он может делать на компьютере всё то же, что и любая программа. { $n ->
        [one] Этот файл не с Modrinth, и Modivi не с чем его сверить:
       *[other] Эти файлы не с Modrinth, и Modivi не с чем их сверить:
    }
    .trust = Ставь, только если доверяешь тому, от кого { $n ->
        [one] он.
       *[other] они.
    }
    .antivirus = Перед установкой антивирус проверит каждый файл.
    .antivirus-off = Антивирус сейчас выключен или его нет — проверить файлы им не получится.
    .antivirus-none = На этом компьютере Modivi не может проверить файлы антивирусом.

## The antivirus found a threat in mods from someone else: they did not go in. Their files are listed under .text.
windows-danger = { $n ->
    [one] Антивирус нашёл опасный мод
   *[other] Антивирус нашёл опасные моды
}
    .text = { $n ->
        [one] Антивирус проверил мод не с Modrinth и нашёл в нём опасное. Modivi его не поставил:
       *[other] Антивирус проверил моды не с Modrinth и нашёл в них опасное. Modivi их не поставил:
    }
    .advice = Лучше больше не бери файлы у того, от кого { $n ->
        [one] он пришёл, и не открывай этот файл сам.
       *[other] они пришли, и не открывай эти файлы сам.
    }
    .ok = Понятно

## A screenshot at full size
# $n: which one; $all: how many.
windows-viewer-count = { $n } из { $all }
windows-viewer-next = Дальше
# A message about a task done in another game than the one shown. $what: the message; $game: that game.
windows-toast-in = { $what } (в «{ $game }»)

## «Отдельной установкой» or «Добавить к моим модам»: the two ways of a pack (screens/dialogs.rs). $game: the game shown.
windows-way-own = Отдельной установкой
    .tip = Своя папка: свои моды, настройки и миры. Твоя игра не меняется.
windows-way-add = Добавить к моим модам
    .tip = Моды сборки встанут к твоим в «{ $game }». Твои моды останутся.
# A mark on the way the window advises.
windows-way-advice = советую
windows-way-name = Название
windows-way-folder = Папка
windows-way-other-folder = Другая папка…
windows-way-mine = Взять мои настройки игры: кнопки, язык, звук и список серверов
windows-way-will = Что будет
windows-way-will-install = В лаунчере Minecraft появится установка «{ $name }» со своей папкой игры.
windows-way-will-plain = Саму игру лаунчер скачает при первом запуске.
# $loader: Fabric or Quilt; $version: its version; $mc: the game version.
windows-way-will-loader = Modivi поставит туда { $loader } { $version } для Minecraft { $mc }. Саму игру лаунчер скачает при первом запуске.
windows-way-will-files = В папку { $n ->
    [one] ляжет { $n } файл
    [few] лягут { $n } файла
   *[many] лягут { $n } файлов
} сборки.
windows-way-will-remove = Убрать эту установку целиком можно в окне «{ games-title }»: ничего не удалится, папка уйдёт в копии.
# A line of «Что будет». $line: one of the texts above.
windows-way-line = •  { $line }
windows-way-what = Что взять: { $n } из { $total }
windows-way-launcher = Закрой лаунчер Minecraft, если он открыт: он перезаписывает свой список установок.
windows-way-ok = Создать установку
# On a message of a task done for another game than the one shown: shows that game.
windows-toast-show = Показать
# «Где играть»: the official launcher, or another one the pack is handed to. $launcher: Prism Launcher or Modrinth App.
windows-way-where = Где играть
windows-way-official = { games-official }
windows-way-will-modrinth = Такую игру Modrinth App у тебя ещё не ставил, поэтому сборку откроет сам Modrinth App: он поставит игру и сразу сделает из сборки установку.
windows-way-will-theirs = Моды и саму игру скачает { $launcher }. Новая установка появится в окне «{ games-title }», когда вернёшься в Modivi; убирают её в самом { $launcher }.
windows-way-open = Открыть в { $launcher }
windows-way-opened = { $launcher } открывается со сборкой
windows-way-not-opened = Не получилось открыть { $launcher }
windows-way-will-install-in = В { $launcher } появится установка «{ $name }».
windows-way-will-their-loader = { $loader } { $version } для Minecraft { $mc } и саму игру { $launcher } скачает при первом запуске.
windows-way-will-their-plain = Саму игру { $launcher } скачает при первом запуске.
windows-way-will-remove-in = Убрать эту установку можно в самом { $launcher }.
windows-way-close = Закрой { $launcher }, если он открыт: Modivi записывает новую установку в его список.
windows-way-will-their-ready = Minecraft { $mc } с { $loader } { $version } у { $launcher } уже стоит: установка будет сразу готова к игре.

windows-way-archive = Лаунчер откроет весь архив, включая моды не с Modrinth. Modivi не проверит их антивирусом. Открывай только сборку, которой доверяешь.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Вышла { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Вышла { $ago }](term-fresh), но она нужна для «{ $name }»
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Все эти обновления вышли меньше суток назад, поэтому галочек нет. Можно подождать до завтра или отметить нужное.
       *[no] Ещё { $n } { $n ->
            [one] обновление без галочки: оно вышло меньше суток назад. Нужно сейчас — отметь.
            [few] обновления без галочек: они вышли меньше суток назад. Нужны сейчас — отметь.
           *[many] обновлений без галочек: они вышли меньше суток назад. Нужны сейчас — отметь.
        }
    }
