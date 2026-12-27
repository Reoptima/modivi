# Texts of src/screens/versions.rs: the window with the versions of an installed file, or of a project not installed yet.

# $name: the mod.
versions-title = Версии «{ $name }»
versions-hint = Нажми на версию, чтобы увидеть, что в ней нового. Если новая глючит, можно вернуть прошлую.
    .new = Нажми на версию, чтобы увидеть, что в ней нового. «Советую» — та, которую ставит кнопка «{ catalog-install }».
versions-changes = Что изменится в { $version }
versions-author = По записям автора мода
versions-pending = Перед заменой Modivi проверит файл и включённые моды.
versions-choose = Выбрать { $version }…
versions-loading = Узнаю, какие есть версии…
# $error: what went wrong.
versions-failed = Не получилось: { $error }
versions-none = На Modrinth нет версий для твоей игры.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Некоторые моды могут не работать со старой версией, даже если проверка не нашла проблем.
versions-unknown-file = Не удалось сверить «{ $name }» с Modrinth. Без этого заменить мод нельзя.
versions-unchecked = Не удалось подтвердить совместимость. Проверь связь с Modrinth, версию игры, вариант мода и канал обновлений. Файл не заменён.
versions-changed = Игра или файлы изменились. Повтори проверку и выбери версию заново.
versions-requires = { $what ->
        [version] Для «{ $name }» нужен мод «{ $mod }» именно версии { $version }.
        [other] Для «{ $name }» нужна определённая версия мода «{ $mod }». Какая — узнать не удалось.
        [mod] Для «{ $name }» нужен мод «{ $mod }», а среди включённых его нет.
       *[nothing] Для «{ $name }» нужен ещё один мод с Modrinth. Как он называется, узнать не удалось.
    }

## The list, in three parts
# $n: how many versions are newer.
versions-newer = Новее твоей · { $n }
versions-now = Стоит сейчас
versions-older = Старее
# The marks of test versions in the list; .tip: what they mean (also under the button of such a version).
versions-beta = бета
    .tip = Пробная версия: автор ещё проверяет её, она может глючить.
versions-alpha = альфа
    .tip = Ранняя пробная версия: автор только начал её проверять, глючить может часто.
# What a screen reader says for a version in the list. $tag: " (бета)", " (альфа)" or nothing; $date: "12 ноября".
versions-row = { $version }{ $tag }, { $date }

## The version picked, at the right (under the list in a narrow window)
# Headings over what changed. $version: the version picked.
versions-brings = Что нового, если обновить до { $version }
versions-takes = Что пропадёт, если вернуть { $version }
versions-own = Что нового в { $version }
versions-is-now = Эта версия стоит сейчас
versions-update = Обновить до { $version }
versions-back = Вернуть { $version }…
    .tip = Та, что стоит сейчас, уйдёт в бэкап — её можно вернуть в окне «{ history-title }»
# The tick under «Вернуть старую»: «Обновить все» is the button over the list of mods.
versions-pin = Закрепить, чтобы «Обновить все» её не трогало
# The list's one part for a project not installed yet.
versions-all = Для твоей игры
# In a row: how many files (variants) one version has.
versions-variants = { $n } { $n ->
        [one] вариант
        [few] варианта
       *[many] вариантов
    }
# In a row: the version the button «Поставить» puts in.
versions-advised = советую
# Over the variants of the version picked; .pick: none picked yet; .switch: the button for another variant of the one installed.
versions-variant = Вариант
    .pick = У этой версии несколько файлов. Выбери, какой поставить: Modivi не знает, какой нужен тебе.
    .switch = Поставить вариант «{ $variant }»
# The button for a project not installed yet.
versions-install = Поставить эту версию
# The tick under it, for another version than the one «Поставить» takes.
versions-hold = Не обновлять автоматически
    .tip = { care-pin-tip } { care-pin-update-tip }
