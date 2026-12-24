
upgrade-loading = З’ясовую, які версії гри вийшли…

upgrade-error = Не вдалося дізнатися список версій: { $error }


upgrade-newest = У тебе вже найновіша версія гри ({ $version }) — перевіряти нічого.

upgrade-target = Нова версія:

upgrade-check = Перевірити

upgrade-snapshots = показувати тестові версії

upgrade-snapshots-tip = Снапшоти й пре-релізи: їх випускають до справжньої версії

upgrade-ok = Можна переходити на { $version }

upgrade-ok-text = Для { $out } { $out ->
        [one] мода
        [few] модів
       *[many] модів
    } уже є версії під неї{ $likely ->
        [0] {""}
        [one] , ще { $likely } найімовірніше запуститься й так
       *[other] , ще { $likely } найімовірніше запустяться й так
    }.

# In place of it when there are no mods.
upgrade-ok-none = Модів у цій грі немає, звіряти нічого.
upgrade-wait = Для Minecraft { $version } готові не всі моди

upgrade-wait-text = Уже вийшли версії для { $out } з { $all }{ $likely ->
        [0] {""}
        [one] , ще { $likely } найімовірніше запуститься й так
       *[other] , ще { $likely } найімовірніше запустяться й так
    }. Моди, які поки не запустяться: { $wait }. Можна почекати — або перейти без них, я їх вимкну.

upgrade-go-title = Перейти на { $version }

upgrade-go-about = Оновлю те, що вже вийшло, вимкну те, що там не запуститься, і переключу лаунчер. Спершу покажу й спитаю; повернути можна однією кнопкою.

upgrade-go-no-loader = Для { $version } поки немає { $loader } — перейти поки не можна.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Однією кнопкою Modivi переводить тільки гру з Fabric або Quilt, а в цій немає завантажувача модів. Просто вибери { $version } у лаунчері.
upgrade-go-only-fabric-quilt = Однією кнопкою вмію переходити тільки з Fabric і Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Схоже, цю версію гри налаштовували вручну. Сам її не перемикаю: зникло б те, що до неї додали. Нову версію з { $loader } ставить його встановлювач: вона з’явиться в лаунчері поруч, а ця залишиться.
upgrade-go-theirs = Версію цієї гри змінює { $launcher } у налаштуваннях встановлення. Моди під нову версію потім оновиш тут. Поставити нову поруч теж можна в ньому.

upgrade-go-prism = Версію цієї інсталяції змінює сам { $launcher }. А нову, з { $version } і твоїми модами, Modivi може встановити поруч.
upgrade-go-beside = { beside-way }…
upgrade-go = Перейти на { $version }…

upgrade-bar-tip = Зелені вже вийшли, сині найімовірніше запустяться, помаранчеві поки ні, сірі — невідомо

upgrade-library = бібліотека
upgrade-held = потрібне { $library }, а його ще немає

upgrade-version = версія { $version }

upgrade-packs = Пакети ресурсів: нові версії вийшли для { $ok } з { $all } (пакети часто працюють і без оновлення).

upgrade-shaders = Шейдери: нові версії вийшли для { $ok } з { $all } (шейдери часто працюють і без оновлення).

upgrade-ready-out = уже вийшли
    .sub = є версії під неї
    .about = Уже вийшли: для нової версії в них є свої версії

upgrade-ready-likely = найімовірніше
    .sub = запустяться й так
    .about = Найімовірніше запустяться: автор не заборонив нові версії, але це не точно

upgrade-ready-not-yet = ще ні
    .sub = поки не запустяться
    .about = Ще не вийшли: поки не запустяться, чекаємо нових версій

upgrade-ready-unknown = невідомо
    .sub = немає на Modrinth
    .about = Невідомо: їх немає на Modrinth — перевір на сайті автора

upgrade-switch = Перейти на Minecraft { $mc }?
    .ok = Перейти на { $mc }

upgrade-switch-test = Це тестова версія гри: у ній бувають помилки, а моди під неї виходять рідко.

upgrade-switch-worlds = У { $place } є речі з модів, яких для { $mc } ще немає. Не заходь туди в новій версії, поки ці моди не вийдуть, — інакше їхні речі там зникнуть назавжди.

upgrade-switch-up = Оновлю
    .card = оновлю
    .short = є версії під неї
    .about = Завантажу з Modrinth версії, зроблені для { $mc }. Старі файли підуть у резервну копію.

upgrade-switch-keep = Залишу
    .card = залишу
    .short = найімовірніше запустяться
    .about = Ці моди не чіпаю — біля кожного написано чому. Найімовірніше, вони запустяться й так, але це не точно.

upgrade-switch-off = Вимкну
    .card = вимкну
    .short = поки не запустяться
    .about = Нових версій поки немає, а старі в новій грі не запустяться. Файли залишаться: увімкнеш, коли вийдуть. Якщо зняти галочку, мод залишиться ввімкненим — і гра з ним, найімовірніше, не запуститься.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — потрібне { $library }, а його ще немає
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — новий мод, без нього не працює: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Перевірені не до кінця, частину файлу не вдалося прочитати заздалегідь: { $names }

upgrade-step-worlds =
    Скопіюю
    світи
    .tip = Перед переходом зроблю копії позначених світів. Не вийде хоч одна — переходу не почну.
upgrade-step-loader =
    { $name } { $loader }
    для { $mc }
    .tip = Поставлю завантажувач модів для нової версії й переключу на нього твою інсталяцію в лаунчері. Пам’ять та інші її налаштування залишаться.

upgrade-step-mods =
    Оновлю
    і вимкну моди
    .tip = Нові версії завантажу тільки з Modrinth і перевірю. Нічого не видаляю: старі файли — у резервну копію, вимкнені залишаються в теці.

upgrade-step-play =
    «Грати» —
    лаунчер завантажить гру
    .tip = Саму гру { $mc } лаунчер завантажить, коли натиснеш «Грати». Це займе кілька хвилин.

upgrade-step-undo =
    Передумаєш —
    «Повернути»
    .tip = Усе повернеться однією кнопкою у вікні «{ history-title }». Світи, відкриті вже в новій версії, повернуться з копій, зроблених перед переходом.

upgrade-window-how = ЯК ЦЕ БУДЕ

upgrade-window-mods = ЩО БУДЕ З МОДАМИ


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
