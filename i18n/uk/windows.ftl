

windows-undo = Повернути

windows-tick-all = Позначити все

windows-untick-all = Зняти все

windows-toast-done = Готово

windows-toast-done-n = Готово: { $n } { $n ->
        [one] зміна
        [few] зміни
       *[many] змін
    }

windows-toast-failed = { $line } (усього змін: { $n })

windows-toast-cancel = Скасувати

windows-toast-undo-tip = Повернути як було: файли чекають у резервній копії

windows-toast-hide = Сховати

windows-undo-title = Повернути як було?

windows-undo-toast-note = Усе, що з’явилося після цієї зміни, не видалиться — воно піде в резервну копію.

windows-news = Що нового:
windows-news-of = Що нового: { $name }
windows-news-fold = Що нового

windows-careful = Обережно

windows-peek-waiting = Перевіряю, чи не зламається щось після оновлення…

windows-peek-failed = Не вдалося перевірити, що зламається: { $error }

windows-peek-fine = Перевірено: за тим, що пишуть самі моди, після оновлення нічого не зламається.

windows-peek-breaks = Так написано в самих нових версіях: з тим, що в тебе стоїть, гра не запуститься.

windows-peek-after = Після оновлення: { $problem }

windows-peek-update-too = Оновити заодно «{ $name }»

windows-peek-hold = Поки не оновлювати «{ $name }»
    .tip = Зніму галочку. Оновиш пізніше, коли вийдуть підходящі версії інших модів

windows-peek-unread = Не всі нові версії вдалося прочитати: { $errors }

windows-kept = Залишу як є ({ $n })

windows-close-launcher = Перед цим закрий гру та лаунчер Minecraft.

windows-close-game = Гра зараз відкрита: усе стане на місце, коли закриєш її. Якщо щось піде не так — усе можна повернути у вікні «{ history-title }».
windows-back-anytime = Якщо щось піде не так — усе можна повернути у вікні «{ history-title }».
windows-close-server = Перед цим зупини сервер. Якщо щось піде не так — усе можна повернути у вікні «{ history-title }» цього сервера.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [1] Поставити мод не з Modrinth?
   *[other] Поставити моди не з Modrinth?
}
    .ok = Поставити
    .wait = Зачекай пару секунд і прочитай, що тут написано
    .text = Мод — це програма: у грі він може робити на комп’ютері все те саме, що й будь-яка програма. { $n ->
        [one] Цей файл не з Modrinth, і Modivi нема з чим його звірити:
       *[other] Ці файли не з Modrinth, і Modivi нема з чим їх звірити:
    }
    .trust = Став, тільки якщо довіряєш тому, від кого { $n ->
        [one] він.
       *[other] вони.
    }
    .antivirus = Перед встановленням антивірус перевірить кожен файл.
    .antivirus-off = Антивірус зараз вимкнений або його немає — перевірити файли ним не вийде.
    .antivirus-none = На цьому комп’ютері Modivi не може перевірити файли антивірусом.

windows-danger = { $n ->
    [1] Антивірус знайшов небезпечний мод
   *[other] Антивірус знайшов небезпечні моди
}
    .text = { $n ->
        [one] Антивірус перевірив мод не з Modrinth і знайшов у ньому небезпечне. Modivi його не поставив:
       *[other] Антивірус перевірив моди не з Modrinth і знайшов у них небезпечне. Modivi їх не поставив:
    }
    .advice = Краще більше не бери файли в того, від кого { $n ->
        [one] він прийшов, і не відкривай цей файл сам.
       *[other] вони прийшли, і не відкривай ці файли сам.
    }
    .ok = Зрозуміло

windows-viewer-count = { $n } з { $all }

windows-viewer-next = Далі
windows-toast-in = { $what } (у «{ $game }»)

windows-way-own = Окремою інсталяцією
    .tip = Своя тека: свої моди, налаштування і світи. Твоя гра не змінюється.
windows-way-add = Додати до моїх модів
    .tip = Моди збірки стануть поруч із твоїми в «{ $game }». Твої моди залишаться.
windows-way-advice = раджу
windows-way-name = Назва
windows-way-folder = Тека
windows-way-other-folder = Інша тека…
windows-way-mine = Взяти мої налаштування гри: кнопки, мову, звук і список серверів
windows-way-will = Що буде
windows-way-will-install = У лаунчері Minecraft з’явиться інсталяція «{ $name }» зі своєю текою гри.
windows-way-will-plain = Саму гру лаунчер завантажить під час першого запуску.
windows-way-will-loader = Modivi поставить туди { $loader } { $version } для Minecraft { $mc }. Саму гру лаунчер завантажить під час першого запуску.
windows-way-will-files = У теку { $n ->
    [one] ляже { $n } файл
    [few] ляжуть { $n } файли
   *[many] ляжуть { $n } файлів
} збірки.
windows-way-will-remove = Прибрати цю інсталяцію повністю можна у вікні «{ games-title }»: нічого не видалиться, тека піде в копії.
windows-way-line = •  { $line }
windows-way-what = Що взяти: { $n } з { $total }
windows-way-launcher = Закрий лаунчер Minecraft, якщо він відкритий: він перезаписує свій список інсталяцій.
windows-way-ok = Створити інсталяцію
windows-toast-show = Показати
windows-way-where = Де грати
windows-way-official = { games-official }
windows-way-will-modrinth = Таку гру Modrinth App у тебе ще не ставив, тому збірку відкриє сам Modrinth App: він поставить гру й одразу зробить зі збірки інсталяцію.
windows-way-will-theirs = Моди й саму гру завантажить { $launcher }. Нова інсталяція з’явиться у вікні «{ games-title }», коли повернешся в Modivi; прибирають її в самому { $launcher }.
windows-way-open = Відкрити в { $launcher }
windows-way-opened = { $launcher } відкривається зі збіркою
windows-way-not-opened = Не вдалося відкрити { $launcher }
windows-way-will-install-in = У { $launcher } з’явиться інсталяція «{ $name }».
windows-way-will-their-loader = { $loader } { $version } для Minecraft { $mc } і саму гру { $launcher } завантажить під час першого запуску.
windows-way-will-their-plain = Саму гру { $launcher } завантажить під час першого запуску.
windows-way-will-remove-in = Прибрати цю інсталяцію можна в самому { $launcher }.
windows-way-close = Закрий { $launcher }, якщо він відкритий: Modivi записує нову інсталяцію в його список.
windows-way-will-their-ready = Minecraft { $mc } з { $loader } { $version } у { $launcher } уже стоїть: інсталяція одразу буде готова до гри.

windows-way-archive = Лаунчер відкриє весь архів, включно з модами не з Modrinth. Modivi не перевірить їх антивірусом. Відкривай лише збірки, яким довіряєш.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Вийшла { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Вийшла { $ago }](term-fresh), але вона потрібна для «{ $name }»
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Усі ці оновлення вийшли менше доби тому, тому позначок немає. Можна почекати до завтра або позначити потрібне.
       *[no] Ще { $n } { $n ->
            [one] оновлення без позначки: воно вийшло менше доби тому. Потрібне зараз — познач.
            [few] оновлення без позначок: вони вийшли менше доби тому. Потрібні зараз — познач.
           *[many] оновлень без позначок: вони вийшли менше доби тому. Потрібні зараз — познач.
        }
    }
