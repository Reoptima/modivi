# The window could not be opened (src/no_window.rs): the system's own message, as Modivi has no window to say it in.
no_window-title = Modivi не открылся
# Linux and macOS: the whole message. $error: what the system said, in its own words.
no_window-text =
    Modivi не смог открыть окно. Чаще всего дело в видеокарте: окно рисует OpenGL, а его даёт её драйвер.

    1. Обнови драйвер видеокарты (Intel, AMD или NVIDIA).
    2. Если ты подключился к этому компьютеру удалённо или Modivi открыт в виртуальной машине, открой его прямо на компьютере.

    Текст ошибки: { $error }

# Windows: the message has three parts: this one, one of the next seven (what to do), and the lines about the card and the error.
no_window-why = Окно Modivi рисует OpenGL, а если он не работает, то Direct3D. Оба даёт драйвер видеокарты. Здесь не запустился ни тот, ни другой.
# $maker: Intel, NVIDIA or AMD.
no_window-do-update = Обнови драйвер видеокарты и перезагрузи компьютер. Новый драйвер есть на сайте { $maker }, а для ноутбука ещё и на сайте того, кто его сделал.
no_window-do-update-any = Обнови драйвер видеокарты и перезагрузи компьютер. Новый драйвер есть на сайте того, кто сделал видеокарту или компьютер.
# The card has only Windows' own spare driver (Microsoft Basic Display Adapter).
no_window-do-install = Для видеокарты { $maker } не поставлен её драйвер: Windows рисует запасным, а в нём OpenGL слишком старый. Поставь драйвер с сайта { $maker } и перезагрузи компьютер.
# $code: the number the Device Manager gives. Its name is the one Windows has in this language.
no_window-do-broken = Windows сообщает, что видеокарта не работает (код { $code }). Причина написана в «Диспетчере устройств», в свойствах видеокарты. Чаще всего помогает заново поставить её драйвер и перезагрузить компьютер.
no_window-do-remote = Ты подключился к этому компьютеру удалённо, а так OpenGL часто не работает. Открой Modivi прямо на самом компьютере.
# $machine: VMware, VirtualBox, Hyper-V…
no_window-do-machine = Modivi открыт в виртуальной машине { $machine }, а её видеокарта не даёт нужный OpenGL. Включи в настройках этой машины 3D-ускорение или открой Modivi на обычном компьютере.
# Asked once more, OpenGL works.
no_window-do-again = Сейчас OpenGL отвечает. Открой Modivi ещё раз. Если окна снова не будет, обнови драйвер видеокарты.

# One line for each card. $version and the date (two digits for the day and the month): of its driver.
no_window-card = Видеокарта: { $name }, драйвер { $version } от { $day }.{ $month }.{ $year }
no_window-card-bare = Видеокарта: { $name }
# $said: the system's own words for its error; $call: the function that failed; $code: the error's number.
no_window-error = Ошибка Windows: { $said } ({ $call }, { $code })
no_window-error-none = Windows не назвала причину ({ $call })
# $version: such as 1.1.0, the one Windows itself has.
no_window-error-old = OpenGL здесь: { $version }. Для Modivi нужен 2.0 или новее.
no_window-error-other = Текст ошибки: { $error }

# The buttons, beside support-bug and common-close. This one opens the page with the drivers.
no_window-site = Открыть сайт { $maker }
no_window-copy = Скопировать
# Comes as the message's last line after «Скопировать».
no_window-copied = Текст скопирован.
