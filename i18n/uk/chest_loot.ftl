# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Дізнатися, що всередині
    .tip = Modivi порахує здобич так само, як це зробить гра, коли відкриють.
chest_loot-fair = У чесній грі Modivi не підказує, що лежить у невідкритих сховищах. Чесну гру вимикають кнопкою «Чесна гра» на карті.
# Suspicious sand or gravel.
chest_loot-unbrushed = Його ще не відкопували.

## What the game will put there
chest_loot-sealed = Ще не відкривали. Коли відкриють, усередині буде ось це.
chest_loot-brushed = Якщо відкопати пензликом, випаде:
chest_loot-hover = Коли відкриють, усередині буде:
# Under a thing the game will put there.
chest_loot-coming = З'явиться тут, коли відкриють.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Буде: { $what }
chest_loot-nothing = Коли відкриють, усередині буде порожньо.
# The title's tip: $id, a loot table's name.
chest_loot-table = Таблиця здобичі: { $id }
chest_loot-anyone = Неважливо, хто відкриє: гравець, лійка чи вибух.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Пораховано без удачі. Якщо в того, хто відкриває, буде ефект «Удача», випаде інакше.
chest_loot-code = { $n ->
        [one] Мод { $mods } може додати сюди свої речі: їх тут немає, і тоді решта ляже в інші комірки.
       *[other] Моди { $mods } можуть додати сюди свої речі: їх тут немає, і тоді решта ляже в інші комірки.
    }
chest_loot-code-any = { $n ->
        [one] Може відрізнятися: { $mods } змінює здобич своїм кодом, а які сховища — з файлів не дізнатися.
       *[other] Може відрізнятися: { $mods } змінюють здобич своїм кодом, а які сховища — з файлів не дізнатися.
    }
chest_loot-rule = { $n ->
        [one] Може відрізнятися: у таблиці є правило мода { $mods }, якого Modivi не знає.
       *[other] Може відрізнятися: у таблиці є правила модів { $mods }, яких Modivi не знає.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] Таблицю здобичі { $tables } записано для старих версій: частину її правил гра пропускає, і Modivi рахує так само.
       *[other] Таблиці здобичі { $tables } записано для старих версій: частину їхніх правил гра пропускає, і Modivi рахує так само.
    }
chest_loot-items = Може відрізнятися: які чари ляжуть на річ мода, залежить від її властивостей, а їх немає у файлах.
chest_loot-map = Куди веде карта, гра вирішить, коли відкриють. Якщо відповідного місця не знайдеться, карти не буде.
chest_loot-biome = Може відрізнятися: таблиця дивиться на біом, а біом цього місця не прочитати.
chest_loot-opener = Може відрізнятися: що випаде, залежить від того, хто відкриє.
chest_loot-world = Може відрізнятися: що випаде, залежить від світу в ту мить, коли відкриють: від погоди, часу, споруд.
chest_loot-odd = Може відрізнятися: у таблиці є правило, яке Modivi рахує не так, як гра.
chest_loot-lost = { $n ->
        [one] Ще { $n } річ не поміститься: гра її не покладе.
        [few] Ще { $n } речі не помістяться: гра їх не покладе.
       *[many] Ще { $n } речей не помістяться: гра їх не покладе.
    }
chest_loot-loose = Як гра розкладе це по комірках, заздалегідь не дізнатися: у сховища мода своє число комірок.

## What is not known
chest_loot-seed = Що всередині, заздалегідь не дізнатися: гра вибере це, коли відкриють.
chest_loot-seed-brushed = Що в ньому, заздалегідь не дізнатися: гра вибере це, коли його відкопають.
chest_loot-version = Для Minecraft { $version } Modivi поки не вміє рахувати здобич заздалегідь.
# $id, a loot table's name.
chest_loot-missing = Таблиці здобичі { $id } немає ні в грі, ні в модах: найімовірніше, усередині буде порожньо.
chest_loot-broken = Таблицю здобичі { $id } Modivi прочитати не зміг: що всередині, тут не дізнатися.
# $list, things' names.
chest_loot-could = Може виявитися: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Ще { $n } невідкрите сховище: дізнатися, що в ньому
        [few] Ще { $n } невідкриті сховища: дізнатися, що в них
       *[many] Ще { $n } невідкритих сховищ: дізнатися, що в них
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Рахую, що лежить у { $n } невідкритому сховищі…
       *[other] Рахую, що лежить у { $n } невідкритих сховищах…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, ще не відкривали
chest_loot-place-brushed = Підозрілий пісок або гравій, ще не відкопували
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Може відрізнятися
