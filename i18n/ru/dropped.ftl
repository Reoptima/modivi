# Texts of src/dropped.rs: a .jar dropped onto the window, and the window about it.

## A mod's file (.jar) dropped onto the window
dropped-hover = Отпусти — проверю мод, прежде чем ставить
# $n: how many files were dropped
dropped-title = { $n ->
        [one] Поставить этот мод?
       *[other] Поставить эти моды?
    }
dropped-reading = Читаю файлы и спрашиваю о них Modrinth…
dropped-careful = Осторожно
dropped-no-loader = В этой игре нет [загрузчика модов](term-loader) (Fabric, Quilt, NeoForge или Forge), поэтому моды в ней работать не будут. Выбери на главной игру с загрузчиком.
dropped-offline = Modrinth сейчас не отвечает, поэтому я проверил только то, что написано в самих файлах.
# A file Modrinth does not know is to go in, but no antivirus is on to look at it first.
dropped-unchecked = Антивирус сейчас выключен или его нет — файлы не с Modrinth проверить им не получится.
dropped-together = Если поставить эти файлы вместе:
dropped-copy = Скопирую файлы в папку mods. Оригиналы останутся на месте.
# $n: how many files will go in
dropped-ok = Поставить ({ $n })
dropped-nothing = Ставить нечего: выбери, что поставить.

## A card for each dropped file
# $version: the mod's version; $author: who made it
dropped-by = Версия { $version } · { $author }
dropped-version = Версия { $version }
dropped-have = Этот мод уже стоит, ничего делать не нужно.
dropped-off = Этот мод у тебя уже есть, но он выключен.
# $version: the version that is in the game now
dropped-replaces = Встанет вместо версии { $version }, а старая уйдёт в резервную копию.
dropped-same = У тебя уже стоит эта же версия ({ $version }).
dropped-older = У тебя уже стоит версия { $version } — она новее этого файла.
# $game: the game shown, like "26.3 — Fabric 0.20.1"
dropped-fits = Подходит к твоей игре ({ $game }).
# $problem: a problem the game has now
dropped-fixes = Это исправит: { $problem }
dropped-how-file = Поставить этот файл
dropped-how-on = Включить его
# $version: the version on Modrinth made for the player's game
dropped-how-modrinth = Скачать с Modrinth версию { $version } — она для твоей игры
dropped-how-skip = Не ставить
dropped-also = Вместе с ним:
dropped-unknown = Modrinth не знает этот файл. Ставь его, только если знаешь, откуда он.
dropped-server = Этот мод нужен только на сервере: в самой игре он ничего не делает.
# $version: a newer version on Modrinth. «Обновить» is the button in the list of mods.
dropped-newer-online = На Modrinth есть версия новее — { $version }. Её можно будет поставить потом кнопкой «Обновить».
dropped-odd-name = У файла странное имя — такой ставить не буду.
dropped-name-taken = В папке модов уже есть другой мод с таким же именем файла — «{ $name }». Переименуй файл и поставь его снова.
dropped-twice = Среди этих файлов есть версия этого мода новее — поставлю её, а эту пропущу.
dropped-broken = Файл не открывается — может быть, он скачался не до конца.
dropped-not-mod = Это не мод для игры: в файле нет описания мода.
