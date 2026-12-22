update-note = { $beta ->
        [0] Вийшла нова версія Modivi — { $version }
       *[other] Вийшла бета-версія Modivi — { $version }
    }

update-note-open = Що нового
update-note-compact =
    { $note }
    { $button }

update-note-getting = Завантажую нову версію Modivi… { $percent }%

update-note-ready = Нову версію Modivi завантажено й перевірено

update-window = { $beta ->
        [0] Нова версія Modivi — { $version }
       *[other] Нова бета-версія Modivi — { $version }
    }

update-window-have = Зараз у тебе { $version }.

update-kicker = { $beta ->
        [0] Версія { $version }
       *[other] Бета-версія { $version }
    }

update-news-none = Тут не написано, що змінилося.

update-go = Оновити
    .tip = Завантажу нову версію з GitHub, перевірю, що вона ціла, і поставлю замість цієї. Ця збережеться, доки нова не запуститься.

update-later = Пізніше

update-page = Сторінка на GitHub
    .tip = Відкрити цю версію на сайті GitHub

update-beta = Це бета-версія: вона майже готова, але в ній бувають помилки. Якщо щось зламається, попередню версію можна завантажити з GitHub.

update-no-file = Для твоєї системи тут немає готового файлу. Його можна взяти на сторінці на GitHub.

update-getting = Завантажено { $done } з { $total }

update-cancel = { common-stop }

update-ready = Готово: нова версія на місці й перевірена. Перезапустити Modivi зараз?

update-ready-later = Якщо не зараз — нова версія відкриється сама, коли наступного разу запустиш Modivi.

update-restart = Перезапустити
    .busy = Зачекай, доки закінчаться зміни

update-not-now = { update-later }

update-restarting = Відкриваю нову версію…

update-failed = Не вдалося оновити: { $error }

update-error-answer = GitHub відповів щось незрозуміле

update-error-busy = GitHub просить зачекати: з цього комп’ютера зараз забагато запитань. Спробуй за годину

update-error-sums = у цій версії немає списку, за яким перевіряють файл, а без перевірки я його не поставлю

update-error-damaged = завантажений файл не збігся з тим, що лежить на GitHub: він зіпсувався дорогою. Я нічого не змінював

update-error-folder = мені не можна змінювати файли в папці, де лежить Modivi. Завантаж нову версію зі сторінки на GitHub і поклади замість цієї

update-error-start = нова версія не запустилася, тому я повернув попередню

update-error-start-file = нова версія не запустилася. Попередня лежить тут: { $file }. Прибери з її назви «.old», і вона знову запрацює

update-done = Modivi оновився: тепер у тебе версія { $version }

update-news-kicker = Що нового у { $version }

update-news-title = Що нового в Modivi

update-news-again = Цю статтю можна відкрити знову в налаштуваннях.

update-news-ok = Зрозуміло

update-section = Оновлення Modivi

update-auto = Дізнаватися про нові версії Modivi

update-auto-hint = Раз на день спитаю в GitHub, чи не вийшла нова версія. Завантажу її, тільки якщо ти сам натиснеш «Оновити».

update-betas = Пропонувати й бета-версії Modivi
update-betas-hint = Бети майже готові, але в них бувають помилки. Без галочки пропоную тільки стабільні версії.
update-betas-stays = Modivi залишиться на цій бета-версії, доки не вийде новіша стабільна версія.

update-version = { $beta ->
        [0] У тебе версія { $version }.
       *[other] У тебе бета-версія { $version }.
    }

update-check = Перевірити зараз
    .tip = Спитати в GitHub, чи немає нової версії

update-found = { $beta ->
        [0] Є версія { $version } — подивитися, що нового
       *[other] Є бета-версія { $version } — подивитися, що нового
    }

update-latest = У тебе найновіша версія.

update-latest-stable = Новішої стабільної версії поки немає.

update-news-open = Що нового у версії { $version }

update-check-failed = Не вдалося перевірити: { $error }
