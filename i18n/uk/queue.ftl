queue-more = Докладніше
queue-go-on = Продовжити
    .tip = Доведу до кінця те, що не зроблено, і докачаю почате з того ж місця.
queue-pause-tip = Зупиню роботу: завантажене збережеться, а продовжити можна будь-коли — докачаю з того ж місця.
queue-line-reading = Перевіряю гру…
queue-line-pack = Дивлюся, що в збірці…
queue-line-getting = Завантажую { $first } · { $mb }
queue-line-getting-two = Завантажую { $first } і { $second } · { $mb }
queue-line-getting-more = Завантажую { $first } і ще { $n } · { $mb }
queue-line-mb = { $got } з { $size }
queue-line-parts = частинами
    .tip = Увімкнено «{ setup-parts }»: тут завантаження завмирали, тому файли йдуть маленькими частинами. Так повільніше, але доходить. Вимкнути можна в «{ setup-title }».
queue-line-doing = { $task }…
queue-line-checking = Перевіряю, що вийшло…
queue-line-pausing = Ставлю на паузу…
queue-line-paused = На паузі: { $task }
queue-line-paused-mb = На паузі: { $task } · { $mb }
queue-line-game = Закрий гру — тоді закінчу: { $task }
queue-line-launcher = Закрий лаунчер Minecraft — тоді закінчу: { $task }
queue-line-offline = Зник інтернет. Продовжу сам, коли з’явиться
queue-line-more = у черзі ще { $n }
queue-line-play = потім відкрию гру
queue-line-done = { $task } — готово
queue-line-failed = Не вийшло: { $n } з { $total }
queue-line-decide = { $n ->
    [1] Одне завдання чекає на твоє рішення
   *[other] Чекають на твоє рішення: { $n }
}
queue-title = Хід роботи
queue-decide = Треба вирішити
queue-now = Зараз: { $task }
queue-now-paused = На паузі: { $task }
queue-cancel-rest = Скасувати решту
    .tip = Те, що вже встало, залишиться, решту робити не буду. Повернути можна в «{ history-title }».
queue-next = Далі
queue-done = Готово
queue-remove = Прибрати з черги
queue-button-named = { $button }: «{ $task }»
queue-parts = Завантажити частинами
queue-pace-finding = Добираю розмір частин під цю мережу.
queue-pace-small = Ця мережа обриває довгі завантаження, тому файли йдуть маленькими частинами. Так повільніше, але доходить.
queue-pace-few = Мережа гальмує, коли частин багато одночасно, тому їх іде менше. Так повільніше, але доходить.
queue-pace-usual = Мережа працює як звичайно: частини великі, швидкість звичайна.
queue-undo = Повернути
queue-space = Місце на диску
queue-stopped = зупинено
queue-stopped-left = зупинено, { $n ->
        [one] лишилася { $n } зміна
        [few] лишилися { $n } зміни
       *[many] лишилося { $n } змін
    }
queue-in-game = у «{ $game }»
queue-files-wait = і ще { $n } { $n ->
    [one] файл чекає
    [few] файли чекають
   *[many] файлів чекають
}
queue-steps = Зроблено { $done } з { $total }
queue-old-stay = Поки нові версії не завантажилися, стоять старі: гра працює як раніше.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Поставити все одно
    .tip = Поставлю нові файли, хоча з ними є ця проблема. Потім усе можна повернути.
queue-hint = Можна ставити ще: нове стане в чергу. Усе можна повернути в «{ history-title }».
queue-paused-hint = На паузі нічого не губиться: завантажене залишиться, «{ queue-go-on }» докачає з того ж місця. Поки пауза, можна грати: старі версії на місці.
queue-in-queue = У черзі
queue-getting-pct = Завантажую, { $pct } %
queue-went = Готово
queue-not-got = Не вийшло
queue-close = Ще не все встановлено
queue-close-state = Зроблено { $done } з { $total }{ $more ->
    [0] .
   *[other] , і в черзі ще { $more }.
}
queue-close-note = Якщо закрити зараз, готове залишиться. Решту Modivi запропонує доставити, коли відкриєш його знову.
queue-close-beside = Нову гру ще не скопійовано. Якщо закрити зараз, вона не з’явиться: потім її треба буде встановити поруч ще раз. Стара гра не зміниться.
queue-close-new = Нової інсталяції ще немає в лаунчері. Якщо закрити зараз, вона не з’явиться: збірку треба буде встановити ще раз.
queue-close-wait = Зачекати
queue-close-now = Закрити зараз
queue-left = Минулого разу не все стало
queue-left-note = Залишилося { $n } { $n ->
    [one] зміна
    [few] зміни
   *[many] змін
}. Можна доставити зараз.
queue-left-go = Доставити решту
queue-left-no = Не треба
queue-left-unmade = Інсталяції «{ $name }» ще немає: минулого разу Modivi закрили раніше, ніж він її зробив.
queue-left-make = Встановити
queue-task-in = { $task } (для «{ $game }»)
queue-line-in = { $what } (для «{ $game }»)
queue-line-stopped = Зупинено: { $task }
queue-line-server = Зупини сервер — тоді закінчу: { $task }

queue-journal-error = Зміни внесено, але журнал не вдалося записати як завжди. Перевір копію в «{ history-title }».

queue-line-copying = Копіюю світ «{ $world }» · { $mb }
queue-line-copying-first = { $task }: копіюю «{ $world }» · { $mb }
queue-line-putting = Повертаю світ «{ $world }» · { $mb }
queue-copies-first = Завантажувач і моди почну змінювати, лише коли всі копії готові й перевірені.
queue-pause-copies = Готові копії збережуться, а недороблену потім почну спочатку.
queue-copies-beside = Стара гра при цьому не змінюється: з неї лише беру копії.
queue-pause-beside = Скопійоване не збережеться: потім почну копіювати спочатку.
