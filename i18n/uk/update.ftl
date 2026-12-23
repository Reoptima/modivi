update-note = { $beta ->
        [0] Вийшла нова версія Modivi — { $version }
       *[other] Вийшла бета-версія Modivi — { $version }
    }

update-note-open = Що нового
update-note-compact =
    { $note }
    { $button }

update-note-getting = Завантажую Modivi { $version }… { $percent }%

update-note-ready = Modivi { $version } завантажено й перевірено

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

update-ready = Готово: Modivi { $version } на місці й перевірений. Перезапустити зараз?

update-ready-later = Якщо не зараз — ця версія відкриється сама, коли наступного разу запустиш Modivi.

update-restart = Перезапустити
    .busy = Зачекай, доки закінчаться зміни

update-not-now = { update-later }

update-restarting = Відкриваю Modivi { $version }…

update-error-answer = GitHub відповів щось незрозуміле

update-error-busy = GitHub просить зачекати: з цього комп’ютера зараз забагато запитань. Спробуй за годину

update-error-sums = у цій версії немає списку, за яким перевіряють файл, а без перевірки я його не поставлю

update-error-damaged = завантажений файл не збігся з тим, що лежить на GitHub: він зіпсувався дорогою. Я нічого не змінював

update-error-folder = мені не можна змінювати файли в папці, де лежить Modivi. Завантаж потрібну версію зі сторінки на GitHub і поклади замість цієї

update-error-start = завантажена версія не запустилася, тому я повернув ту, що була

update-error-start-file = завантажена версія не запустилася. Та, що була, лежить тут: { $file }. Прибери з її назви «.old», і вона знову запрацює

update-done = Готово: тепер у тебе Modivi { $version }

update-news-kicker = Що нового у { $version }

update-news-title = Що нового в Modivi

update-news-again = Цю статтю можна відкрити знову в налаштуваннях.

update-news-ok = Зрозуміло

update-back-title = Повернути стабільну версію { $version }?
update-back-stays = Моди, світи, налаштування й копії залишаться як є. Усе, що записано в «{ history-title }», можна буде повернути й у { $version }.
update-back-not = Того, що з’явилося лише в бета-версії, у { $version } немає. Зроблене з її допомогою залишиться, а самі ці кнопки й сторінки повернуться, коли вийде нова стабільна версія.
update-back-queue = Спершу закінчи або прибери зміни, які чекають у черзі: { $version } може їх не зрозуміти.
update-back-go = Повернути { $version }
    .tip = Завантажу її з GitHub, перевірю, що вона ціла, і поставлю замість цієї. Ця збережеться, доки та не запуститься.

update-section = Оновлення Modivi

update-auto = Дізнаватися про нові версії Modivi

update-auto-hint = Раз на день спитаю в GitHub, чи не вийшла нова версія. Завантажу її, тільки якщо ти сам натиснеш «Оновити».

update-betas = Пропонувати й бета-версії Modivi
update-betas-hint = Бети майже готові, але в них бувають помилки. Без галочки пропоную тільки стабільні версії.
update-betas-stays = Modivi залишиться на цій бета-версії, доки не вийде новіша стабільна версія.
update-back = Повернути стабільну { $version }
    .tip = Спершу скажу, що зміниться, і запитаю
update-back-any = Повернути стабільну версію

update-version = { $beta ->
        [0] У тебе версія { $version }.
       *[other] У тебе бета-версія { $version }.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Версія Modivi: { $version }
       *[other] Версія Modivi: { $version } (бета)
    }
    .tip = Відкрити «{ update-section }»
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
