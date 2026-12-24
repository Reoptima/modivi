# Texts of src/upgrade.rs: «Новая версия игры»: which mods are already out for a newer Minecraft, and the move to it.

## The new game version page
upgrade-loading = Узнаю, какие версии игры вышли…
# $error: why it failed.
upgrade-error = Не получилось узнать список версий: { $error }
# $version: the game version now.
upgrade-newest = У тебя уже самая новая версия игры ({ $version }) — проверять нечего.
# Before the list of versions to pick.
upgrade-target = Новая версия:
upgrade-check = Проверить
upgrade-snapshots = показывать тестовые версии
upgrade-snapshots-tip = Снапшоты и пре-релизы: их выпускают до настоящей версии
# Headline when every mod can move. $version: the new game version.
upgrade-ok = Можно переходить на { $version }
# $out: mods that have versions for it; $likely: mods that will most likely run anyway (0: not said).
upgrade-ok-text = Для { $out } { $out ->
        [one] мода
        [few] модов
       *[many] модов
    } уже есть версии под неё{ $likely ->
        [0] {""}
        [1] , ещё один скорее всего запустится и так
       *[other] , остальные { $likely } скорее всего запустятся и так
    }.
# Headline when some mods are not ready. $version: the new game version.
# In place of it when there are no mods.
upgrade-ok-none = Модов в этой игре нет, сверять нечего.
upgrade-wait = Для Minecraft { $version } готовы не все моды
# $out of $all mods have versions for it; $likely: will most likely run anyway (0: not said); $wait: will
# not run yet.
upgrade-wait-text = Уже { $out ->
        [one] вышел
       *[other] вышли
    } { $out } из { $all }{ $likely ->
        [0] {""}
        [one] , ещё { $likely } скорее всего запустится и так
       *[other] , ещё { $likely } скорее всего запустятся и так
    }. { $wait } { $wait ->
        [one] мод пока не запустится
        [few] мода пока не запустятся
       *[many] модов пока не запустятся
    }: можно подождать — или перейти без { $wait ->
        [1] него, я его выключу
       *[other] них, я их выключу
    }.
# Moving to the new version in one go. $version: the new game version.
upgrade-go-title = Перейти на { $version }
upgrade-go-about = Обновлю то, что уже вышло, выключу то, что там не запустится, и переключу лаунчер. Сначала покажу и спрошу; вернуть можно одной кнопкой.
# $loader: Fabric or Quilt; $version: the new game version.
upgrade-go-no-loader = { $loader } для { $version } пока не вышел — перейти пока нельзя.
# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Одной кнопкой Modivi переводит только игру с Fabric или Quilt, а в этой нет загрузчика модов. Просто выбери { $version } в лаунчере.
upgrade-go-only-fabric-quilt = Одной кнопкой умею переходить только с Fabric и Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Похоже, эту версию игры настраивали вручную. Сам её не переключаю: её добавки пропали бы. Новую версию с { $loader } ставит его установщик: она появится в лаунчере рядом, а эта останется.
# In place of the button that moves the game, for a game of another launcher. $launcher: its name.
upgrade-go-theirs = Версию этой игры меняет { $launcher } в настройках установки. Моды под новую версию потом обновишь здесь. Поставить новую рядом тоже можно в нём.
# A game of Prism Launcher: in place of the move. $launcher: its name; $version: the new game version.
upgrade-go-prism = Версию этой установки меняет сам { $launcher }. А новую, с { $version } и твоими модами, Modivi может поставить рядом.
# The button; it asks first.
upgrade-go-beside = { beside-way }…
# The button; it asks first.
upgrade-go = Перейти на { $version }…
# Hover text on the coloured bar.
upgrade-bar-tip = Зелёные уже вышли, синие скорее всего запустятся, оранжевые пока нет, серые — неизвестно
# Next to a mod's name: it is a library.
upgrade-library = библиотека
# After a mod's name: it is out itself, but not the mod or library it needs.
upgrade-held = нужен { $library }, а его ещё нет
# $version: the mod's version for the new game.
upgrade-version = версия { $version }
# Under the mods. $ok of $all enabled packs have new versions.
upgrade-packs = Ресурспаки: новые версии вышли для { $ok } из { $all } (паки часто работают и без обновления).
upgrade-shaders = Шейдеры: новые версии вышли для { $ok } из { $all } (паки часто работают и без обновления).

## Moving to another game version. $mc: the new game version (such as 1.21.5).
upgrade-switch = Перейти на Minecraft { $mc }?
    .ok = Перейти на { $mc }
# An orange line under the title for a snapshot.
upgrade-switch-test = Это тестовая версия игры: в ней бывают ошибки, а моды под неё выходят редко.
# $place: which worlds, as the worlds file gives it ("мире «Остров»").
upgrade-switch-worlds = В { $place } есть вещи из модов, которых для { $mc } ещё нет. Не заходи туда в новой версии, пока эти моды не выйдут, — иначе их вещи там пропадут навсегда.
# Three cards, each with a list. The value is the heading of its group of ticks, one short word (what will
# be done); .card: the same word on the card, after the number; .short: under it; .about: over the list.
upgrade-switch-up = Обновлю
    .card = обновлю
    .short = есть версии под неё
    .about = Скачаю с Modrinth версии, сделанные для { $mc }. Старые файлы уйдут в бэкап.
upgrade-switch-keep = Оставлю
    .card = оставлю
    .short = скорее всего запустятся
    .about = Эти моды не трогаю — у каждого написано почему. Скорее всего они запустятся и так, но это не точно.
upgrade-switch-off = Выключу
    .card = выключу
    .short = пока не запустятся
    .about = Новых версий пока нет, а старые в новой игре не запустятся. Файлы останутся: включишь, когда выйдут. Если снять галочку, мод останется включённым — и игра с ним скорее всего не запустится.
# A mod that stays as it is. $why: the reason, from the scan.
upgrade-switch-kept = { $name } — { $why }
# A mod switched off though it is out: what it needs ($library) is not.
upgrade-switch-held = { $name } — нужен { $library }, а его ещё нет
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — новый мод, без него не работает: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Проверены не до конца, часть файла не удалось прочитать заранее: { $names }
# The steps, how it will go: two short lines each under a picture; .tip: on hover.
upgrade-step-worlds =
    Скопирую
    миры
    .tip = Перед переходом сделаю копии отмеченных миров. Не получится хоть одна — переход не начну.
# $name: Fabric or Quilt; $loader: the version of its loader.
upgrade-step-loader =
    { $name } { $loader }
    для { $mc }
    .tip = Поставлю загрузчик модов для новой версии и переключу на него твою установку в лаунчере. Память и остальные её настройки останутся.
upgrade-step-mods =
    Обновлю
    и выключу моды
    .tip = Новые версии скачаю только с Modrinth и проверю. Ничего не удаляю: старые файлы — в бэкап, выключенные остаются в папке.
upgrade-step-play =
    «Играть» —
    лаунчер скачает игру
    .tip = Саму игру { $mc } лаунчер скачает, когда нажмёшь «Играть». Это займёт несколько минут.
upgrade-step-undo =
    Передумаешь —
    «Вернуть»
    .tip = Всё вернётся одной кнопкой в окне «{ history-title }». Миры, которые уже открывал в новой версии, вернутся из копий, сделанных перед переходом.

## How ready the mods are for the new version: a card's words (.sub: the line under its number), and
## .about: what it means (hover text, and the heading over its mods).
upgrade-ready-out = уже вышли
    .sub = есть версии под неё
    .about = Уже вышли: для новой версии у них есть свои версии
upgrade-ready-likely = скорее всего
    .sub = запустятся и так
    .about = Скорее всего запустятся: автор не запретил новые версии, но это не точно
upgrade-ready-not-yet = ещё нет
    .sub = пока не запустятся
    .about = Ещё не вышли: пока не запустятся, ждём новых версий
upgrade-ready-unknown = неизвестно
    .sub = нет на Modrinth
    .about = Неизвестно: их нет на Modrinth — проверь на сайте автора

## The window before switching to another version of the game
# Grey captions over the parts of the window, in capitals.
upgrade-window-how = КАК ЭТО БУДЕТ
upgrade-window-mods = ЧТО БУДЕТ С МОДАМИ
# The title of the box about the worlds.
# Small buttons over one card's list of ticks.
upgrade-window-tick-all = { windows-tick-all }
upgrade-window-untick-all = { windows-untick-all }
