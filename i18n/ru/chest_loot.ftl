# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Узнать, что внутри
    .tip = Modivi посчитает добычу так же, как это сделает игра, когда откроют.
chest_loot-fair = В честной игре Modivi не подсказывает, что лежит в неоткрытых хранилищах. Честную игру выключают кнопкой «Честная игра» на карте.
# Suspicious sand or gravel.
chest_loot-unbrushed = Его ещё не откапывали.

## What the game will put there
chest_loot-sealed = Ещё не открывали. Когда откроют, внутри будет вот это.
chest_loot-brushed = Если откопать кисточкой, выпадет:
chest_loot-hover = Когда откроют, внутри будет:
# Under a thing the game will put there.
chest_loot-coming = Появится здесь, когда откроют.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Будет: { $what }
chest_loot-nothing = Когда откроют, внутри будет пусто.
# The title's tip: $id, a loot table's name.
chest_loot-table = Таблица добычи: { $id }
chest_loot-anyone = Не важно, кто откроет: игрок, воронка или взрыв.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Посчитано без удачи. Если у открывающего будет эффект «Удача», выпадет иначе.
chest_loot-code = { $n ->
        [one] Мод { $mods } может добавить сюда свои вещи: их здесь нет, и тогда остальные лягут в другие ячейки.
       *[other] Моды { $mods } могут добавить сюда свои вещи: их здесь нет, и тогда остальные лягут в другие ячейки.
    }
chest_loot-code-any = { $n ->
        [one] Может отличаться: { $mods } меняет добычу своим кодом, а какие хранилища — по файлам не узнать.
       *[other] Может отличаться: { $mods } меняют добычу своим кодом, а какие хранилища — по файлам не узнать.
    }
chest_loot-rule = { $n ->
        [one] Может отличаться: в таблице есть правило мода { $mods }, которого Modivi не знает.
       *[other] Может отличаться: в таблице есть правила модов { $mods }, которых Modivi не знает.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] Таблица добычи { $tables } записана для старых версий: часть её правил игра пропускает, и Modivi считает так же.
       *[other] Таблицы добычи { $tables } записаны для старых версий: часть их правил игра пропускает, и Modivi считает так же.
    }
chest_loot-items = Может отличаться: какие чары лягут на вещь мода, зависит от её свойств, а их нет в файлах.
chest_loot-map = Куда ведёт карта, игра решит, когда откроют. Если подходящего места не найдётся, карты не будет.
chest_loot-biome = Может отличаться: таблица смотрит на биом, а биом этого места не прочесть.
chest_loot-opener = Может отличаться: что выпадет, зависит от того, кто откроет.
chest_loot-world = Может отличаться: что выпадет, зависит от мира в тот миг, когда откроют: от погоды, времени, построек.
chest_loot-odd = Может отличаться: в таблице есть правило, которое Modivi считает не так, как игра.
chest_loot-lost = { $n ->
        [one] Ещё { $n } вещь не поместится: игра её не положит.
        [few] Ещё { $n } вещи не поместятся: игра их не положит.
       *[many] Ещё { $n } вещей не поместятся: игра их не положит.
    }
chest_loot-loose = Как игра разложит это по ячейкам, заранее не узнать: у хранилища мода своё число ячеек.

## What is not known
chest_loot-seed = Что внутри, заранее не узнать: игра выберет это, когда откроют.
chest_loot-seed-brushed = Что в нём, заранее не узнать: игра выберет это, когда его откопают.
chest_loot-version = Для Minecraft { $version } Modivi пока не умеет считать добычу заранее.
# $id, a loot table's name.
chest_loot-missing = Таблицы добычи { $id } нет ни в игре, ни в модах: скорее всего, внутри будет пусто.
chest_loot-broken = Таблицу добычи { $id } Modivi прочитать не смог: что внутри, здесь не узнать.
# $list, things' names.
chest_loot-could = Может оказаться: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Ещё { $n } неоткрытое хранилище: узнать, что в нём
        [few] Ещё { $n } неоткрытых хранилища: узнать, что в них
       *[many] Ещё { $n } неоткрытых хранилищ: узнать, что в них
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Считаю, что лежит в { $n } неоткрытом хранилище…
       *[other] Считаю, что лежит в { $n } неоткрытых хранилищах…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, ещё не открывали
chest_loot-place-brushed = Подозрительный песок или гравий, ещё не откапывали
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Может отличаться
