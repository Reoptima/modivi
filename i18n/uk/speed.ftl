# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Моди для швидкості, дальність промальовування до снаги комп’ютеру й пам’ять для гри.
speed-home = Гра гальмує? Підкажу, які моди її пришвидшать і що змінити.
    .button = Пришвидшити гру

## The screen
speed-title = Гра гальмує?
speed-about = Що допоможе грі йти швидше: моди для швидкості, що їй заважає, як далеко вона малює світ і скільки в неї пам’яті.

speed-trouble = Що заважає
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine і { $with } разом не працюють: гра може не запуститися або гальмувати ще дужче. Краще залишити { $with }.
    .button = Вимкнути OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } і { $second } роблять те саме й заважають один одному. Досить одного.
    .button = Вимкнути { $second }
# $name: the shader pack.
speed-shaders = Увімкнено шейдери «{ $name }». Гарно, але для відеокарти це найважче. Якщо гра гальмує, спробуй без них.
    .button = Вимкнути шейдери

speed-mods = Моди для швидкості
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Лише відомі моди.
       *[other] Лише відомі моди, які ставлять мільйони гравців.
    } На Modrinth перевірено, що вони є для { $game }.
speed-asking = Дивлюся на Modrinth, що є для { $game }…
speed-no-loader = Моди ставляться разом із завантажувачем модів: Fabric, NeoForge чи іншим. У цієї версії гри його немає.
speed-offline = Не вдалося запитати Modrinth. Перевір інтернет.
    .button = Спробувати знову
speed-all-set = Усе головне для швидкості вже стоїть.
# $names: the mods for speed that are here.
speed-already = Вже стоять: { $names }
speed-install = Поставити
    .tip = Завантажу з Modrinth разом з усім, що йому потрібно. Прибрати можна у вікні «{ history-title }».
speed-turn-on = Увімкнути
    .tip = Він уже є, тільки вимкнений. Увімкну його.
# $n: how many mods.
speed-install-all = Поставити всі: { $n }
    .tip = Завантажу їх з Modrinth разом з усім, що їм потрібно. Одна кнопка у вікні «{ history-title }» поверне все як було.

# What each mod does.
speed-mod-sodium = Малює світ набагато швидше. Зазвичай дає найбільше кадрів за секунду.
speed-mod-embeddium = Малює світ набагато швидше. Це Sodium для Forge і NeoForge.
speed-mod-lithium = Пришвидшує сам світ: мобів, механізми, фізику. У грі нічого не змінюється.
speed-mod-canary = Пришвидшує сам світ: мобів, механізми, фізику. Це Lithium для Forge.
speed-mod-ferritecore = Грі потрібно менше пам’яті.
speed-mod-modernfix = Гра запускається швидше й бере менше пам’яті.
speed-mod-immediatelyfast = Швидше малює написи, значки й предмети на екрані та в меню.
speed-mod-entityculling = Не малює мобів і скрині, яких не видно за стінами.
speed-mod-moreculling = Не малює сторони блоків, яких однаково не видно: наприклад, усередині листя.
speed-mod-dynamicfps = Коли гра згорнута або ти в іншому вікні, вона майже не навантажує комп’ютер.
speed-mod-badoptimizations = Прибирає зайву роботу: з небом, світлом і мапами в руках.
speed-mod-c2me = Швидше створює й завантажує нові місця світу.
speed-mod-scalablelux = Швидше рахує світло, тож світ завантажується швидше.
speed-mod-slipstream = Швидше виводить готові кадри на екран Мака.
speed-mod-gla = Дає грі OpenGL 4.6 замість старої версії 4.1 від Apple: його просять складні шейдери й моди на кшталт Voxy. Частина його коду закрита: автор її не публікує.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Дальність промальовування
# $render, $sim: chunks now.
speed-distance-now = Зараз: промальовування — { $render } { $render ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }, симуляція — { $sim } { $sim ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }
speed-distance-about = Промальовування — як далеко видно світ. Симуляція — як далеко навколо тебе світ живе: ростуть рослини, ходять моби. Що менше, то легше комп’ютеру.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = У комп’ютера { $gb } ГБ пам’яті. Йому під силу промальовування { $render } і симуляція { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Промальовування й так менше: збільшувати його Modivi не буде.
       *[sim] Симуляція й так менша: збільшувати її Modivi не буде.
    }
speed-distance-ok = Для комп’ютера з { $gb } ГБ пам’яті це саме те.
speed-distance-set = Поставити { $render } і { $sim }
    .tip = Туман стане ближчим, а гра піде швидше. Повернути можна у вікні «{ history-title }».
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Коли пам’яті не вистачає, гра завмирає ривками або вилітає: тоді дай їй більше. Якщо вистачає, зайва гру не пришвидшить. { setup-memory-hint }
speed-no-file = У гри ще немає своїх налаштувань. Запусти її хоч раз — і тут можна буде змінити дальність.
speed-next-start = Гра підхопить зміни, коли запуститься наступного разу. Будь-яку з них можна повернути у вікні «{ history-title }».
