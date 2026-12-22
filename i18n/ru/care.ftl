# Texts of src/care.rs: pinned versions, mods that do not work together, abandoned mods.

## A pinned version. «Обновить все» is the button that updates everything at once.
care-pin = Закрепить эту версию
care-pin-tip = Тогда «Обновить все» не будет трогать этот файл, и значка обновления у него не будет. Обновить его сам можно всегда.
care-pin-on = Закреплено: «Обновить все» этот файл не трогает.
# $version: the newer version that is held back
care-pin-held = Есть новая версия { $version }, но файл закреплён, поэтому сам не обновится.
care-pin-update = Всё равно обновить
care-pin-update-tip = Закрепление останется — уже на новой версии.
care-pin-mark = Закреплён: «Обновить все» его не трогает
care-pin-mark-held = Закреплён. Есть новая версия: { $version }

## Mods that do not work together, from the list inside Modivi (data/known.txt)
# $a, $b: the names of the two mods
care-known-renderer = «{ $a }» и «{ $b }» вместе не работают: оба переделывают, как игра рисует мир. Игра может не запуститься или вылететь.
care-known-shaders = «{ $a }» и «{ $b }» вместе не работают: оба включают шейдеры и мешают друг другу. Игра может не запуститься или вылететь.
care-known-replaced = «{ $b }» уже умеет всё, что делал «{ $a }», и вместе они мешают друг другу.
# $name: the mod the button switches off
care-known-fix = Выключить «{ $name }»

## Abandoned mods: only a note, with similar mods on the mod's page
# $years: whole years since the project last changed on Modrinth; $mc: the game version
care-stale = «{ $name }» давно не обновлялся: последний раз больше { $years ->
        [1] года
       *[other] { $years } лет
    } назад, и версии для { $mc } у него на Modrinth нет. Пока он работает — всё хорошо.
care-archived = Авторы больше не развивают «{ $name }»: на Modrinth он в архиве. Пока он работает — всё хорошо.
care-stale-home = { care-stale } Похожие моды есть на его странице.
care-archived-home = { care-archived } Похожие моды есть на его странице.
care-similar = Похожие моды
care-similar-wait = Ищу похожие моды…
care-similar-none = Похожих модов для твоей игры не нашлось.
care-similar-error = Не получилось найти похожие моды: { $error }
care-similar-tip = Открыть страницу этого мода
# $author: who made it; $count: downloads, like "15 тыс."; $n: the number for the plural form (1000 for a thousand
# and more); $about: one line about the mod
care-similar-line = { $author } · { $count } { $n ->
        [one] скачивание
        [few] скачивания
       *[many] скачиваний
    } · { $about }
