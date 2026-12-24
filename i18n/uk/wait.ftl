# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } і { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Дивився сьогодні о { $time }.
        [1] Дивився вчора о { $time }.
       *[other] Дивився { $when }.
    }
wait-count = { $n ->
        [one] Готовий { $n } мод
        [few] Готові { $n } моди
       *[many] Готові { $n } модів
    } з { $all }.

wait-page = Почекати моди
    .about = Познач моди, без яких не перейдеш, а на «{ main-nav-home }» буде видно, які з них уже вийшли для { $version }.
    .go = Чекаю { $version }…
wait-page-next = Почекати наступну версію
    .about = Коли вийде нова версія Minecraft, на «{ main-nav-home }» буде видно, які моди для неї готові.
    .go = Чекаю наступну
wait-page-waiting = Чекаємо { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }
wait-page-names = { $names }.
wait-who = Кого чекати…
wait-stop = Більше не чекати

wait-choose = Чекати Minecraft { $version }
    .about = Познач моди, без яких не перейдеш. Коли для { $version } вийдуть усі позначені, на «{ main-nav-home }» з’явиться кнопка переходу.
    .ok = Чекати
wait-choose-ready = { $n ->
        [one] Уже готовий { $n } мод
        [few] Уже готові { $n } моди
       *[many] Уже готові { $n } модів
    } з { $all }
wait-choose-list = Ще не готові
wait-choose-risk = Без нього зникнуть речі у { $place }
wait-choose-held = Сам уже вийшов, але йому { $kind ->
        [library] потрібна бібліотека { $needs }, а її
       *[mod] потрібен мод { $needs }, а його
    } ще немає
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Сам уже вийшов, але поки не працює разом із { $needs }
wait-choose-stale = Не оновлювався понад рік, може й не вийти
wait-choose-updated = Оновлювався { $ago }
wait-choose-not-yet = Версії під неї ще немає
wait-choose-libraries = Бібліотеки позначати не треба: мод вважаю готовим, коли вийшли й потрібні йому бібліотеки.
wait-choose-unknown = { $n ->
        [1] Мод { $names } не з Modrinth, про нього дізнатися не можу. Подивись у автора.
       *[other] Моди { $names } не з Modrinth, про них дізнатися не можу. Подивись у авторів.
    }
wait-choose-net = Поки чекаєш, Modivi раз на день питає в Modrinth і { $loader }, що вийшло.

wait-home = Чекаємо Minecraft { $version }
wait-home-next = Чекаємо наступну версію Minecraft
    .text = Найновіша зараз { $version }, вона в тебе і стоїть. Вийде наступна — покажу, які моди для неї готові.
wait-home-ready = Для Minecraft { $version } вийшли всі моди, на які ти чекаєш
wait-home-off = { $n ->
        [1] { $names } ще не вийшов: під час переходу він вимкнеться.
       *[other] { $names } ще не вийшли: під час переходу вони вимкнуться.
    }
wait-home-asking = Дізнаюся, що вже вийшло…
wait-home-silent = Поки не вдалося дізнатися, що вийшло. Спробую ще раз пізніше.
wait-home-loader = { $loader } для неї ще не вийшов, без нього моди не працюють.
wait-home-newer = Уже вийшла { $version }, і моди можуть виходити одразу під неї.
wait-home-held = Залишився { $name }: сам він вийшов, а { $kind ->
        [library] його бібліотека { $needs }
       *[mod] потрібний йому мод { $needs }
    } ще ні.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Залишився { $name }: сам він вийшов, але поки не працює разом із { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Нові версії вийшли, залишилося перевірити самі файли.
wait-home-part = { $n ->
        [1] { $came } уже вийшов.
       *[other] { $came } уже вийшли.
    } Чекаємо ще { $rest }.
wait-home-names = Чекаємо { $names }.
wait-home-old = { $site ->
        [none] Так було { $ago }: відтоді дізнатися не вдається, немає зв’язку.
       *[other] Так було { $ago }: відтоді { $site } не відповідає.
    }
wait-newer = Чекати { $version }
wait-how = Як перейти
wait-absent = { $n ->
        [one] Чекаємо ще { $n } мод для { $version }
        [few] Чекаємо ще { $n } моди для { $version }
       *[many] Чекаємо ще { $n } модів для { $version }
    }
    .about = { $names }. Вийдуть — поставиш їх звідси.
wait-put = Для { $version } вийшли: { $names }
    .ok = Встановити
wait-missing = Цих модів не було для { $version }, коли ставилася гра. Коли вийдуть, на «{ main-nav-home }» з'явиться кнопка «{ wait-put.ok }».
wait-missing-out = { $name }: уже вийшов
