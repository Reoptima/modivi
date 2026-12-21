# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Где на одной клавише сразу несколько действий и как их развести.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Пробел"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [1] Одна клавиша занята сразу несколькими действиями
        [one] { $n } клавиша занята сразу несколькими действиями
        [few] { $n } клавиши заняты сразу несколькими действиями
       *[many] { $n } клавиш заняты сразу несколькими действиями
    }
    .text = Например, { $key }: «{ $first }» и «{ $second }». Нажмёшь в игре — сработают оба.
    .button = Поменять клавиши

## The screen
# The same name on its tile in «Ещё» and in Ctrl+K.
keys-title = Клавиши
keys-about = Здесь видно, где на одной клавише висят сразу несколько действий. Нажмёшь такую в игре — сработают все сразу.
keys-reading = Читаю настройки игры…
keys-no-file = У игры ещё нет своих настроек. Запусти её хоть раз — и здесь появятся её клавиши.
keys-all-good = Все клавиши разведены
    .text = Ни одна клавиша не занята двумя действиями сразу.
# A caption over the cards. $n: how many keys.
keys-real = Мешают друг другу · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] Сразу { $n } действие
        [few] Сразу { $n } действия
       *[many] Сразу { $n } действий
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = игра
# An action and whose it is, in a list.
keys-action-of = «{ $action }» ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Кнопка мыши { $n }
keys-change-button = Другая клавиша
    .tip = Выбрать для этого действия другую клавишу
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Тоже на одной клавише, но это не мешает · { $n }
    .text = Так бывает нарочно. Менять ничего не нужно.
keys-calm-game = Так устроено в самой игре: F3 открывает экран отладки, а вместе с другими клавишами делает ещё много всего.
keys-calm-sometimes = Одно из них работает только в творческом режиме или в режиме наблюдателя, поэтому мешают они редко.
keys-calm-held = Это клавиша-помощник: мод нарочно поставил её туда, где палец и так лежит, когда крадёшься или бежишь.
keys-calm-one-mod = Оба действия из одного мода: так задумал его автор. Обычно одно работает в меню, а другое — в мире.
keys-calm-gone = Одно из них — от мода, который сейчас выключен или убран. Игра сама забудет его клавишу, когда запустится без него.
# The names of the game's own menus, as the game shows them.
keys-where = В самой игре это «Настройки...» → «Управление...» → «Назначение клавиш...». Всё, что поменяешь здесь, игра подхватит, когда запустится в следующий раз.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "игра" or the mod's name).
keys-change = Новая клавиша для «{ $action }»
    .of = Новая клавиша для «{ $action }» ({ $whose })
    .text = Нажми клавишу на клавиатуре. Можно и кнопку мыши: среднюю или боковую. Esc — отмена.
keys-change-waiting = Жду, какую клавишу ты нажмёшь…
keys-change-same = Это та же клавиша, что и сейчас.
keys-change-free = Эта клавиша свободна.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Она уже занята: { $names }. Нажмёшь в игре — сработает и то, и другое.
       *[other] Она уже занята: { $names }. Нажмёшь в игре — сработает всё сразу.
    }
keys-change-free-keys = Свободные клавиши:
keys-change-keypad = Нажал на цифровом блоке справа? Тогда возьми эту:
keys-change-ok = Поставить
keys-change-none = Без клавиши
    .tip = Убрать у этого действия клавишу совсем. Вернуть можно в окне «{ history-title }».
