# Texts of src/screens/mod_page.rs: a mod's page: its facts, what is new in its versions.

## What changed in new versions
page-news-loading = Загружаю, что нового…
# $error: why it failed.
page-news-error = Не получилось загрузить, что изменилось: { $error }
page-news-none = Автор не написал, что изменилось.
# A version with no notes.
page-news-empty = Без описания.
# $n: how many more versions are not shown.
page-news-more = И ещё { $n } { $n ->
        [one] версия
        [few] версии
       *[many] версий
    } раньше — они есть на странице мода на Modrinth.

## A mod's page
# $name: who made it.
page-author = автор: { $name }
page-remove-tip = Файл уйдёт в резервную копию — его можно вернуть в окне «{ history-title }»
page-versions-tip = Поставить другую версию, например вернуть прошлую
# The same button on the page of a project not installed yet.
page-versions-new-tip = Выбрать версию до того, как поставить
# Beside the version: a newer one has no file of the variant installed. $variant: its name ("Lite").
page-variant-gone = Вышла { $version }, но варианта «{ $variant }» в ней нет, поэтому сам он не обновится
    .pick = Выбрать вариант
# The button on a mod's or a shader's page that opens its own settings (in the lists, a small button with these tips).
page-settings = Настройки
# Under the header. $version: the installed version.
page-on = Включён · версия { $version }
page-off = Выключен · версия { $version }
# The same without a version (a file that does not say it).
page-on-bare = Включён
page-off-bare = Выключен
# Beside the state when a newer version waits, before its button. $version: it, with " (бета)" or " (альфа)".
page-newer = Есть новая { $version }
# Beside «Поставить» on a page from the catalog: whether the project has files for this game, by what its page
# lists. $game: for a mod the game as the menu says it, «26.3 — Fabric 0.20.1»; for a resource pack or a shader the
# game's version alone, «26.3» (the loader does not matter to them).
page-fits = Подходит к { $game }
page-fits-not = Нет версии для твоей игры: { $game }
# A file Modrinth does not know (it answered): a line, and a button that looks for its name in the catalog.
page-not-on-modrinth = Этого файла нет на Modrinth, поэтому картинок и описания с сайта здесь нет.
page-find-like = Найти похожий на Modrinth
    .tip = Поищу в «{ main-nav-catalog }» по названию файла
page-spare = Это лишняя копия
# $version: the other copy's version. «Убрать» is the button above (pages-remove).
page-spare-text = Рядом стоит этот же мод версии { $version }, а игра возьмёт только одну. Эту лучше убрать — кнопка «Убрать» наверху.
# The facts in the column on the right (small headings).
page-requirements = Что нужно для { $version }
page-fact-sides = Где нужен
page-fact-series = Серия
page-fact-addon-to = Дополнение к
page-fact-addons = Дополнения
page-fact-needed-by = Нужен для
page-fact-requires = Сам требует
page-fact-world = Мир
page-fact-file = Файл
page-fact-id = ID
page-fact-license = Лицензия
page-modrinth = Страница на Modrinth
# The fold in the column on the right: the file, its id, licence, where it is shown.
page-details = Подробнее
# Under a long list of mods in the facts. $n: how many there are.
page-all = Показать все { $n }
page-fewer = Свернуть
# Hover text on a mod's name in the facts.
page-open-tip = Открыть страницу этого мода
# Which list the mod is shown in: a heading, then three choices (the names of the lists).
page-mark-title = Где показывать
page-mark-auto = Сам решит
page-mark-mods = { pages-tab-mods }
page-mark-libraries = { pages-tab-libraries }
page-reveal = Показать файл
    .tip = Откроет папку, где лежит этот файл
# A folded block. $version: the new version; $have: the installed one.
page-news = Что нового в { $version } (у тебя { $have })
page-loading = Загружаю описание и картинки…
# $error: why it failed.
page-error = Описание с Modrinth не загрузилось: { $error }

## Buttons and words used on several pages
# Under a mod's name: how many times it was downloaded. $count: the number, already short ("12 тыс."); $n: the
# number for the plural form (1000 for a thousand and more, said in thousands or millions).
page-downloads = { $count } { $n ->
        [one] скачивание
        [few] скачивания
       *[many] скачиваний
    }
