versions-title = Версії «{ $name }»

versions-hint = Натисни на версію, щоб побачити, що в ній нового. Якщо нова глючить, можна повернути попередню.
    .new = Натисни на версію, щоб побачити, що в ній нового. «Раджу» — та, яку ставить кнопка «{ catalog-install }».

versions-changes = Що зміниться у { $version }
versions-author = За нотатками автора мода
versions-pending = Перед заміною Modivi перевірить файл і ввімкнені моди.
versions-choose = Вибрати { $version }…
versions-loading = З’ясовую, які є версії…

versions-failed = Не вдалося: { $error }

versions-none = На Modrinth немає версій для твоєї гри.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Деякі моди можуть не працювати зі старою версією, навіть якщо перевірка не знайшла проблем.
versions-unknown-file = Не вдалося звірити «{ $name }» з Modrinth. Без цього замінити мод не можна.
versions-unchecked = Не вдалося підтвердити сумісність. Перевір зв’язок із Modrinth, версію гри, варіант мода й канал оновлень. Файл не замінено.
versions-changed = Гра або файли змінилися. Повтори перевірку й вибери версію ще раз.
versions-requires = { $what ->
        [version] Для «{ $name }» потрібен мод «{ $mod }» саме версії { $version }.
        [other] Для «{ $name }» потрібна певна версія мода «{ $mod }». Яка саме — дізнатися не вдалося.
        [mod] Для «{ $name }» потрібен мод «{ $mod }», а серед увімкнених його немає.
       *[nothing] Для «{ $name }» потрібен ще один мод із Modrinth. Як він називається, дізнатися не вдалося.
    }

versions-newer = Новіші за твою · { $n }

versions-now = Стоїть зараз

versions-older = Старіші

versions-beta = бета
    .tip = Пробна версія: автор ще перевіряє її, вона може глючити.

versions-alpha = альфа
    .tip = Рання пробна версія: автор тільки почав її перевіряти, глючити може часто.

versions-row = { $version }{ $tag }, { $date }

versions-brings = Що нового, якщо оновити до { $version }

versions-takes = Що зникне, якщо повернути { $version }

versions-own = Що нового в { $version }

versions-is-now = Ця версія стоїть зараз

versions-update = Оновити до { $version }

versions-back = Повернути { $version }…
    .tip = Та, що стоїть зараз, піде в резервну копію — її можна повернути у вікні «{ history-title }»

versions-pin = Закріпити, щоб «Оновити все» її не чіпало

versions-all = Для твоєї гри

versions-variants = { $n } { $n ->
        [one] варіант
        [few] варіанти
       *[many] варіантів
    }

versions-advised = раджу

versions-variant = Варіант
    .pick = У цієї версії кілька файлів. Вибери, який поставити: Modivi не знає, який потрібен тобі.
    .switch = Поставити варіант «{ $variant }»

versions-install = Поставити цю версію

versions-hold = Не оновлювати автоматично
    .tip = { care-pin-tip } { care-pin-update-tip }
