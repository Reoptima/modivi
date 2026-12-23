# Texts of src/update.rs: Modivi updating itself from its page on GitHub.

## The quiet note at the bottom of the side menu while there is a newer Modivi. $version: "0.2.0". $beta: 0 a finished
## version, 1 a beta ("0.2.0-beta.1").
update-note = { $beta ->
        [0] Вышла новая версия Modivi — { $version }
       *[other] Вышла бета-версия Modivi — { $version }
    }
# Its button: opens the window with what is new.
update-note-open = Что нового
# The compact side menu's button for the note: its tip, the note and then what pressing it does.
update-note-compact =
    { $note }
    { $button }
# While it downloads: a newer version, or the stable one a beta goes back to. $percent: how much is done, 0 to 100.
update-note-getting = Скачиваю Modivi { $version }… { $percent }%
# When that version is already in place.
update-note-ready = Modivi { $version } скачан и проверен

## The window with what is new. $version: the new version; $beta: 0 a finished one, 1 a beta.
update-window = { $beta ->
        [0] Новая версия Modivi — { $version }
       *[other] Новая бета-версия Modivi — { $version }
    }
# $version: the one running now.
update-window-have = Сейчас у тебя { $version }.
# The small line in a pill above the title. $version: the new version; $beta: 1 when it is a beta.
update-kicker = { $beta ->
        [0] Версия { $version }
       *[other] Бета-версия { $version }
    }
update-news-none = Тут не написано, что поменялось.
# The main button. .tip: on hover.
update-go = Обновить
    .tip = Скачаю новую версию с GitHub, проверю, что она целая, и поставлю вместо этой. Эта сохранится, пока новая не запустится.
update-later = Позже
# Opens this version's page in the browser.
update-page = Страница на GitHub
    .tip = Открыть эту версию на сайте GitHub
# Above the buttons when the new version is a beta.
update-beta = Это бета-версия: она почти готова, но в ней бывают ошибки. Если что-то сломается, прежнюю версию можно скачать с GitHub.
# The version has no ready file for this computer's system.
update-no-file = Для твоей системы тут нет готового файла. Его можно взять на странице на GitHub.
# While it downloads. $done, $total: sizes with their units ("3 МБ", "12 МБ").
update-getting = Скачано { $done } из { $total }
update-cancel = { common-stop }
update-ready = Готово: Modivi { $version } на месте и проверен. Перезапустить сейчас?
update-ready-later = Если не сейчас — эта версия откроется сама, когда запустишь Modivi в следующий раз.
# Closes this Modivi and opens the new one. .busy: on hover while files are being changed.
update-restart = Перезапустить
    .busy = Подожди, пока закончатся изменения
update-not-now = { update-later }
update-restarting = Открываю Modivi { $version }…

## Why it did not work. They go after "Не получилось:" or "Не получилось проверить:".
update-error-answer = GitHub ответил что-то непонятное
# GitHub answers only so many questions an hour from one computer.
update-error-busy = GitHub просит подождать: с этого компьютера сейчас слишком много вопросов. Попробуй через час
update-error-sums = в этой версии нет списка, по которому проверяют файл, а без проверки я его не поставлю
update-error-damaged = скачанный файл не совпал с тем, что лежит на GitHub: он испортился по дороге. Я ничего не менял
update-error-folder = мне нельзя менять файлы в папке, где лежит Modivi. Скачай нужную версию со страницы на GitHub и положи вместо этой
update-error-start = скачанная версия не запустилась, поэтому я вернул ту, что была
# The same, when the old one could not be put back by itself. $file: where it is now.
update-error-start-file = скачанная версия не запустилась. Та, что была, лежит здесь: { $file }. Убери из её имени «.old», и она снова заработает

# A message after Modivi has put another version of itself in and started it. $version: that one.
update-done = Готово: теперь у тебя Modivi { $version }

## The article about this version: it opens by itself once after an update, and from the settings.
# The small line in a pill above its title. $version: this version.
update-news-kicker = Что нового в { $version }
# Its title, when the article has none of its own.
update-news-title = Что нового в Modivi
# Small words next to the button that closes it.
update-news-again = Эту статью можно открыть снова в настройках.
update-news-ok = Понятно

## The question before a beta goes back to the stable version $version: what stays, and what that one does not have.
update-back-title = Вернуть стабильную версию { $version }?
update-back-stays = Моды, миры, настройки и копии останутся как есть. Всё, что записано в «{ history-title }», можно будет вернуть и в { $version }.
update-back-not = Того, что появилось только в бета-версии, в { $version } нет. Сделанное с её помощью останется, а сами эти кнопки и страницы вернутся, когда выйдет новая стабильная версия.
# Instead of the button being there: changes still wait in the queue, or are left from last time («queue-left»).
update-back-queue = Сначала закончи или убери изменения, которые ждут своей очереди: { $version } может их не понять.
update-back-go = Вернуть { $version }
    .tip = Скачаю её с GitHub, проверю, что она целая, и поставлю вместо этой. Эта сохранится, пока та не запустится.

## The part of the settings window.
update-section = Обновления Modivi
update-auto = Узнавать о новых версиях Modivi
update-auto-hint = Раз в день спрошу у GitHub, не вышла ли новая версия. Скачаю её, только если ты сам нажмёшь «Обновить».
# A switch: betas of Modivi are offered as well. The words for betas are those of setup-channel-beta.
update-betas = Предлагать и бета-версии Modivi
update-betas-hint = Беты почти готовы, но в них бывают ошибки. Без галочки предлагаю только стабильные версии.
# Under it, when this Modivi is a beta and the switch is off.
update-betas-stays = Modivi останется на этой бета-версии, пока не выйдет стабильная версия новее.
# Under that, a button: back to the stable version, its number $version. Never offered by itself. .tip: on hover.
update-back = Вернуть стабильную { $version }
    .tip = Сначала скажу, что изменится, и спрошу
# The same, while it is not known yet which one that is: pressed, GitHub is asked first.
update-back-any = Вернуть стабильную версию
# $version: the one running now; $beta: 1 when it is a beta.
update-version = { $beta ->
        [0] У тебя версия { $version }.
       *[other] У тебя бета-версия { $version }.
    }
# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Версия Modivi: { $version }
       *[other] Версия Modivi: { $version } (бета)
    }
    .tip = Открыть «{ update-section }»
update-check = Проверить сейчас
    .tip = Спросить у GitHub, нет ли новой версии
# A link that opens the window. $version: the new version; $beta: 1 when it is a beta.
update-found = { $beta ->
        [0] Есть версия { $version } — посмотреть, что нового
       *[other] Есть бета-версия { $version } — посмотреть, что нового
    }
update-latest = У тебя самая новая версия.
# The same for a beta with betas switched off: only the finished versions were asked for.
update-latest-stable = Стабильной версии новее пока нет.
# A link that opens the article about this version. $version: this version.
update-news-open = Что нового в версии { $version }
# $error: what went wrong.
update-check-failed = Не получилось проверить: { $error }
