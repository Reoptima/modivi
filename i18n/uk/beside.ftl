beside-way-move = Перейти
    .about = Ця ж гра стане { $to }. Передумаєш — повернеш однією кнопкою.
beside-way = Встановити поруч
    .about = { $from } залишиться як є, а { $to } стане окремою інсталяцією зі своєю текою.
beside-title = Встановити Minecraft { $to } поруч?
beside-worlds = Скопіюю світи в нову гру
    .about = У { $from } вони залишаться як є. Далі це різні світи: що збудуєш в одному, в іншому не з'явиться.
beside-reading = Дивлюся світи й налаштування…
beside-lost = { $count ->
        [1] У копії світу { $worlds }
       *[other] У копіях світів { $worlds }
    } зникнуть речі з { $mods }: для { $to } { $n ->
        [1] цього мода
       *[other] цих модів
    } ще немає.
beside-takes = ЩО ЩЕ ВЗЯТИ З { $from }
beside-take-own = Налаштування гри та список серверів
beside-take-mods = Налаштування модів
beside-take-packs = Ресурспаки й шейдери: { $n }
beside-take-marks = Карти, позначки та схеми з модів
beside-down = завантажу
    .about = є версії під { $to }
beside-keep = скопіюю
    .about = найімовірніше запустяться
beside-gone = не поставлю
    .about = для { $to } ще немає
beside-names = { $names }.
beside-gone-names = { $names }. У { $from } { $n ->
        [1] він залишиться.
       *[other] вони залишаться.
    }
beside-wait = Чекати їх: на «{ main-nav-home }» буде видно, коли вони вийдуть
beside-room = Усе разом займе до { $need }, на диску вільно { $free }
beside-short = Усе разом займе до { $need }, на диску бракує { $lack }. Зніми позначку з того, що не потрібно, або звільни місце.
beside-close-game = Перед цим закрий гру.
beside-rest = моди й налаштування
beside-carried = З { $version } скопійовано все, що позначено
beside-made = Minecraft { $to } стоїть поруч із { $from }
beside-made-official = У лаунчері Minecraft з'явилася інсталяція «{ $name }». Саму гру він завантажить, коли вперше натиснеш «Грати».
beside-made-theirs = У { $launcher } з'явилася інсталяція «{ $name }». Саму гру він завантажить під час першого запуску.
beside-made-mods = У ній { $n ->
        [one] { $n } мод
        [few] { $n } моди
       *[many] { $n } модів
    }{ $own ->
        [yes] {" "}і твої налаштування гри.
       *[no] .
    }
beside-made-worlds = { $n ->
        [1] Скопійовано світ { $names }.
       *[other] Скопійовано світи { $names }.
    }
beside-made-old = { $from } не змінилася: ті самі моди, налаштування й світи.
beside-made-failed = { $n ->
        [one] { $n } мод не завантажився
        [few] { $n } моди не завантажилися
       *[many] { $n } модів не завантажилися
    }. Довантажити можна в «{ queue-title }», кнопкою «{ ui-retry }».
beside-made-gone = Для { $to } ще не { $n ->
        [1] вийшов { $names }. У новій грі його немає
       *[other] вийшли { $names }. У новій грі їх немає
    }{ $wait ->
        [yes] , на «{ main-nav-home }» буде видно, коли { $n ->
            [1] він вийде.
           *[other] вони вийдуть.
        }
       *[no] .
    }
beside-made-now = Зараз у Modivi відкрита { $from }. Перемкнутися можна завжди: натисни на назву гри на «{ main-nav-home }».
beside-made-open = Відкрити { $to } в Modivi
beside-made-stay = Залишитися в { $from }
beside-remove-theirs = Інсталяція піде з { $launcher }: її моди, налаштування й світи переїдуть у копії Modivi. Нічого не видаляється, повернути її можна в «{ history-title }».
beside-played = У цих світах там уже грали
    .about = Вони підуть разом із текою. У { $from } залишаться попередні світи, без того, що збудовано в новій грі.
