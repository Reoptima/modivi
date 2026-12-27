sharing-title = Поділитися збіркою модів
sharing-about = Віддати свою збірку модів файлом, картинкою або через Wi-Fi — або взяти чужу.

sharing-give = Віддати свою

sharing-take = Взяти чужу

sharing-picture = Картинка збірки модів

sharing-picture-hint = Найпростіше: скопіюю картинку — встав її в чат. Тому, хто її отримає, досить скопіювати її та натиснути в Modivi «{ sharing-take-paste }» або { $keys }. У картинку потрапляє тільки те, що є на Modrinth.

sharing-picture-make = Зробити картинку

sharing-wifi = Через Wi-Fi — на комп’ютер поруч

sharing-wifi-hint = Якщо ви в одній мережі Wi-Fi. Передається все, навіть моди не з Modrinth. На тому комп’ютері відкриють «Взяти чужу» і «Через Wi-Fi».

sharing-wifi-start = Поділитися через Wi-Fi

sharing-file = Файл збірки модів

sharing-file-hint = Тому, хто отримає цей файл, досить вибрати його в Modivi, у «{ sharing-take }», або перетягнути у вікно — і в нього будуть ті самі моди, пакети ресурсів і шейдери. Файл відкриється і в Prism, і в Modrinth App.

sharing-save = Зберегти все в «Завантаження»

sharing-pick = Вибрати, що покласти…
    .tip = Прибрати те, чим не хочеш ділитися, або взяти тільки потрібне

sharing-list = Список текстом

sharing-list-hint = Назви й посилання — щоб надіслати в чат.

sharing-copy = Скопіювати список

sharing-copied = Список скопійовано — встав його в чат

sharing-server = Моди для сервера

sharing-server-hint = Складу в окрему теку тільки те, що потрібно серверу (без мінікарт, шейдерів та іншого «для очей»), і напишу, який Fabric туди поставити.

sharing-server-make = Зібрати моди для сервера
sharing-server-own = Сервер на цьому комп’ютері? Відкрий «{ own_server-title }»
    .tip = Там Modivi сам звірить моди сервера з твоїми й поправить їх

sharing-server-done = Моди для сервера зібрано: { $folder }

sharing-server-failed = Не вдалося зібрати моди для сервера: { $error }

sharing-take-wifi = Через Wi-Fi

sharing-take-wifi-hint = Якщо комп’ютер зі збіркою поруч, у тій самій мережі Wi-Fi, і на ньому вже натиснули «Поділитися через Wi-Fi».

sharing-take-wifi-find = Знайти збірки модів поруч

sharing-take-picture = Картинкою

sharing-take-picture-hint = Скопіюй картинку збірки з чату й натисни «{ sharing-take-paste }» (або { $keys }). Картинку у файлі вибери кнопкою або перетягни в це вікно.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Вставити картинку
    .tip = Візьму картинку, яку ти скопіював, як через { $keys }, і покажу, що в цій збірці.
sharing-take-picture-choose = Вибрати картинку…

sharing-take-file = Файлом

sharing-take-file-hint = Файл збірки (.mrpack) вибери кнопкою або перетягни в це вікно. Спершу покажу, що зміниться, і тільки потім спитаю.
sharing-take-file-choose = Вибрати файл збірки модів…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Відкриється вікно вибору файлу, одразу в «Завантаженнях». Вибрати можна й у будь-якій іншій теці.

sharing-pack-saving = Зберігаю збірку…

sharing-pack-saved = Збірку збережено: { $file }

sharing-pack-failed = Не вдалося зберегти збірку: { $error }

sharing-picture-name = Збірка модів для Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } мод
        [few] { $n } моди
       *[many] { $n } модів
    }

sharing-picture-packs = { $n ->
        [one] { $n } пакет ресурсів
        [few] { $n } пакети ресурсів
       *[many] { $n } пакетів ресурсів
    }

sharing-picture-shaders = { $n ->
        [one] { $n } шейдер
        [few] { $n } шейдери
       *[many] { $n } шейдерів
    }

sharing-picture-how = Скопіюй цю картинку й натисни в Modivi «{ sharing-take-paste }» або { $keys } — і в тебе буде така сама збірка.

sharing-picture-left = { $n ->
        [1] Не вмістився в картинку — його немає на Modrinth: { $names }. Такий файл можна передати тільки файлом збірки.
       *[other] Не вмістилися в картинку — їх немає на Modrinth ({ $n }): { $names }. Такі файли можна передати тільки файлом збірки.
    }

sharing-picture-copy = Скопіювати картинку

sharing-picture-save = Зберегти в «Завантаження»

sharing-picture-copied = Картинку скопійовано — встав її в чат ({ $keys })

sharing-picture-saved = Картинку збережено: { $file }

sharing-picture-save-failed = Не вдалося зберегти картинку: { $error }

sharing-picture-too-big = Не вдалося зробити картинку: стільки файлів в одну не вміщається. Краще збережи файл збірки.

sharing-picture-empty = Не вдалося зробити картинку: жодного вибраного файлу немає на Modrinth.

sharing-give-title = Ділюся через Wi-Fi

sharing-give-code = Код збірки модів

sharing-give-how = На іншому комп’ютері відкрий Modivi, «{ main-nav-more }», «{ sharing-title }», вкладку «{ sharing-take }» і «{ sharing-take-wifi }». Там буде ця збірка з кодом { $code }.

sharing-give-waiting = Чекаю, поки збірку візьмуть…

sharing-give-served = Віддано файлів: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows може спитати, чи можна Modivi користуватися мережею. Натисни «{ $allow }» — інакше з інших комп’ютерів тебе не побачать.
    [macos] macOS може спитати, чи дозволити Modivi вхідні з’єднання. Дозволь — інакше з інших комп’ютерів тебе не побачать.
   *[other] Якщо на комп’ютері ввімкнено брандмауер, дозволь у ньому Modivi вхідні з’єднання — інакше з інших комп’ютерів тебе не побачать.
}
sharing-allow-access = Дозволити доступ
sharing-cancel = Скасувати

sharing-give-trouble = Тебе не видно з іншого комп’ютера?

sharing-give-trouble-text = { $os ->
    [windows] Перевір, що ви в одній мережі Wi-Fi і вона не гостьова. Якщо Windows питала про мережу й там натиснули «{ $cancel }», дозволь Modivi мережу в налаштуваннях Windows: знайди Modivi в списку й постав обидві галочки. Для цього потрібні права адміністратора цього комп’ютера.
    [macos] Перевір, що ви в одній мережі Wi-Fi і вона не гостьова. Якщо macOS питала про мережу й з’єднання заборонили, дозволь їх Modivi в налаштуваннях брандмауера macOS. Для цього потрібні права адміністратора цього комп’ютера.
   *[other] Перевір, що ви в одній мережі Wi-Fi і вона не гостьова. Якщо на комп’ютері ввімкнено брандмауер (наприклад, ufw або firewalld), дозволь у ньому Modivi вхідні з’єднання.
}

sharing-give-settings = Відкрити налаштування Windows

sharing-give-stopped = Роздачу через Wi-Fi завершено: 15 хвилин ніхто не брав збірку.

sharing-give-failed = Не вдалося почати роздачу через Wi-Fi: { $error }

sharing-give-resume-title = Тривала роздача збірки через Wi-Fi

sharing-give-resume = Modivi закрився, поки тривала роздача збірки. Поділитися знову, щоб її змогли взяти до кінця?

sharing-give-resume-ok = Поділитися знову

sharing-give-resume-no = Не треба

sharing-take-title = Збірки модів поруч

sharing-take-looking = Шукаю збірки у твоїй мережі Wi-Fi…

sharing-take-none = Поки нікого. Перевір:

sharing-take-none-shared = на другому комп’ютері натиснули «Поділитися через Wi-Fi», і там видно код;

sharing-take-none-network = ви в одній мережі Wi-Fi, і вона не гостьова;

sharing-take-none-allowed = якщо там питали, чи можна Modivi користуватися мережею, — це треба було дозволити.

sharing-take-found = Звір код з екраном того комп’ютера й натисни «Взяти».

sharing-take-other-game = Ця збірка для Minecraft { $theirs }, а в тебе { $mine }.

sharing-take-get = Взяти

sharing-take-failed = Не вдалося взяти збірку: { $why }

sharing-take-unreachable = той комп’ютер не відповідає. Може, вікно роздачі там уже закрито? Спробуй ще раз.

sharing-take-cut = зв’язок обірвався. Спробуй ще раз.

sharing-take-too-big = збірка завелика.

sharing-take-listing = Отримую список…

sharing-take-unfinished = Не доведено до кінця: збірка через Wi-Fi, отримано файлів { $done } з { $total }.

sharing-take-wrong = файл «{ $file }» прийшов не таким, як у списку.

sharing-get-from-friend = Файли прийдуть просто з іншого комп’ютера — інтернет для цього не потрібен.

sharing-get-title = Беру збірку модів через Wi-Fi

sharing-get-step-list = Список

sharing-get-step-files = Файли

sharing-get-step-put = На місця

sharing-get-step-check = Перевірка
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: пройдено
sharing-get-step-now = { $step }: зараз

sharing-get-files = Отримано файлів: { $done } з { $total } ({ $size } з { $all })

sharing-get-now = Зараз: { $file }

sharing-get-waiting = Того комп’ютера зараз не видно. Чекаю, коли на ньому знову відкриють роздачу через Wi-Fi, — усе отримане збережеться.

sharing-get-later = Можна закрити вікно і навіть Modivi: наступного разу продовжу з того самого місця.

sharing-get-paused = Не доведено до кінця: отримано файлів { $done } з { $total }. Продовжити? На тому комп’ютері треба знову відкрити роздачу через Wi-Fi.

sharing-get-putting = Ставлю файли на місце…

sharing-get-done = Готово! Усі файли на місці: { $n }.

sharing-get-missing = Не на місці файлів: { $n } — { $names }. Можна спробувати ще раз.

sharing-get-continue = Продовжити

sharing-get-cancel = Скасувати зовсім

sharing-pick-title = Що покласти в збірку модів

sharing-pick-hint = Зніми галочки з того, чим не хочеш ділитися, — або натисни «{ windows-untick-all }» і познач тільки потрібне. Те, без чого позначені моди не запустяться, додасться автоматично.

sharing-pick-find = Знайти…

sharing-pick-mods = Моди ({ $n })

sharing-pick-libraries = Бібліотеки ({ $n })

sharing-pick-packs = Пакети ресурсів ({ $n })

sharing-pick-shaders = Шейдери ({ $n })

sharing-pick-needed = потрібен для «{ $name }»

sharing-pick-strange = не з Modrinth: прийде без галочки

sharing-pick-strange-picture = не з Modrinth: у картинку не потрапить

sharing-strangers = Не з Modrinth: { $names }. { $n ->
    [1] Цей мод прийде
   *[other] Ці моди прийдуть
} без галочки, і той, хто їх отримає, сам вирішить, ставити { $n ->
    [1] його
   *[other] їх
} чи ні.

sharing-pick-save = Зберегти в «Завантаження» ({ $n })

sharing-pick-picture = Зробити картинку ({ $n })

sharing-pick-wifi = Поділитися через Wi-Fi ({ $n })


sharing-import-failed = Не вдалося відкрити збірку: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = цей файл не картинка, або його не вдається відкрити

sharing-import = Встановити збірку модів «{ $name }»?
    .ok = Встановити
    .nothing = Встановлювати нічого: усе з цієї збірки в тебе вже є.
    .pick = Познач, що взяти. Твої моди, яких немає в збірці, залишаться на місці.

sharing-world-card-hint = Один файл: твій світ і моди, з якими в ньому грали.

sharing-world-card-button = Вибрати світ

sharing-world-take = Світ з модами

sharing-world-take-hint = Файл світу (.mrpack або .zip) вибери кнопкою або перетягни в це вікно. Світ з’явиться в «Грі наодинці» поруч із твоїми, а твої світи залишаться як є.
sharing-world-take-choose = Вибрати файл світу…

sharing-world-import = Поставити світ «{ $world }» з модами?
    .alone = Поставити світ «{ $world }»?

sharing-way-why-game = Збірку зроблено для «{ $theirs }», а в тебе «{ $mine }»: тому окремою інсталяцією. Твоя гра і її світи не зміняться.
sharing-way-why-mods = У «{ $game }» уже є свої моди, а збірку складали без них: тому окремою інсталяцією.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Де створити теку нової інсталяції

sharing-get-blocked = Антивірус заблокував файлів: { $n }. Не завантажуватиму їх знову.

sharing-changed-pack = Якщо збірка змінилася, скасуй отримання й вибери її знову.
