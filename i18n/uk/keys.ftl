# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Де на одній клавіші одразу кілька дій і як їх розвести.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Пробіл"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [1] Одна клавіша зайнята одразу кількома діями
        [one] { $n } клавіша зайнята одразу кількома діями
        [few] { $n } клавіші зайняті одразу кількома діями
       *[many] { $n } клавіш зайняті одразу кількома діями
    }
    .text = Наприклад, { $key }: «{ $first }» і «{ $second }». Натиснеш у грі — спрацюють обидві.
    .button = Змінити клавіші

## The screen
keys-title = Клавіші
keys-about = Тут видно, де на одній клавіші висять одразу кілька дій. Натиснеш таку в грі — спрацюють усі разом.
keys-reading = Читаю налаштування гри…
keys-no-file = У гри ще немає своїх налаштувань. Запусти її хоч раз — і тут з’являться її клавіші.
keys-all-good = Усі клавіші розведені
    .text = Жодна клавіша не зайнята двома діями одразу.
# A caption over the cards. $n: how many keys.
keys-real = Заважають одна одній · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] Одразу { $n } дія
        [few] Одразу { $n } дії
       *[many] Одразу { $n } дій
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = гра
# An action and whose it is, in a list.
keys-action-of = «{ $action }» ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Кнопка миші { $n }
keys-change-button = Інша клавіша
    .tip = Вибрати для цієї дії іншу клавішу
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Теж на одній клавіші, але це не заважає · { $n }
    .text = Так буває навмисно. Нічого міняти не треба.
keys-calm-game = Так влаштовано в самій грі: F3 відкриває екран налагодження, а разом з іншими клавішами робить ще багато всього.
keys-calm-sometimes = Одна з них працює лише в режимі творчости або в режимі спостерігача, тож заважають вони рідко.
keys-calm-held = Це клавіша-помічник: мод навмисно поставив її туди, де палець і так лежить, коли крадешся чи біжиш.
keys-calm-one-mod = Обидві дії з одного мода: так задумав його автор. Зазвичай одна працює в меню, а друга — у світі.
keys-calm-gone = Одна з них — від мода, який зараз вимкнений або прибраний. Гра сама забуде його клавішу, коли запуститься без нього.
# The names of the game's own menus, as the game shows them.
keys-where = У самій грі це «Налаштування…» → «Керування…» → «Призначення клавіш…». Усе, що зміниш тут, гра підхопить, коли запуститься наступного разу.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "гра" or the mod's name).
keys-change = Нова клавіша для «{ $action }»
    .of = Нова клавіша для «{ $action }» ({ $whose })
    .text = Натисни клавішу на клавіатурі. Можна й кнопку миші: середню або бічну. Esc — скасувати.
keys-change-waiting = Чекаю, яку клавішу ти натиснеш…
keys-change-same = Це та сама клавіша, що й зараз.
keys-change-free = Ця клавіша вільна.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Вона вже зайнята: { $names }. Натиснеш у грі — спрацює і те, й інше.
       *[other] Вона вже зайнята: { $names }. Натиснеш у грі — спрацює все одразу.
    }
keys-change-free-keys = Вільні клавіші:
keys-change-keypad = Натиснув на цифровому блоці праворуч? Тоді візьми цю:
keys-change-ok = Поставити
keys-change-none = Без клавіші
    .tip = Зовсім прибрати клавішу в цієї дії. Повернути можна у вікні «{ history-title }».
