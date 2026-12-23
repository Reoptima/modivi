# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Моды для скорости, дальность прорисовки по силам компьютеру и память для игры.
speed-home = Игра тормозит? Подскажу, какие моды её ускорят и что поменять.
    .button = Ускорить игру

## The screen
# The same name in Ctrl+K and in the tour.
speed-title = Игра тормозит?
speed-about = Что поможет игре идти быстрее: моды для скорости, что ей мешает, как далеко она рисует мир и сколько у неё памяти.

speed-trouble = Что мешает
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine и { $with } вместе не работают: игра может не запуститься или тормозить ещё сильнее. Лучше оставить { $with }.
    .button = Выключить OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } и { $second } делают одно и то же и мешают друг другу. Хватит одного.
    .button = Выключить { $second }
# $name: the shader pack.
speed-shaders = Включены шейдеры «{ $name }». Красиво, но видеокарте с ними тяжелее всего. Если игра тормозит, попробуй без них.
    .button = Выключить шейдеры

speed-mods = Моды для скорости
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
# $mac: yes when the Mac's own mods are in the list, which far fewer people use.
speed-mods-about = { $mac ->
        [yes] Только известные моды.
       *[other] Только известные моды, которые ставят миллионы игроков.
    } На Modrinth проверено, что они есть для { $game }.
speed-asking = Смотрю на Modrinth, что есть для { $game }…
speed-no-loader = Моды ставятся вместе с загрузчиком модов: Fabric, NeoForge или другим. У этой версии игры его нет.
speed-offline = Не получилось спросить Modrinth. Проверь интернет.
    .button = Попробовать снова
speed-all-set = Всё главное для скорости уже стоит.
# $names: the mods for speed that are here.
speed-already = Уже стоят: { $names }
speed-install = Поставить
    .tip = Скачаю с Modrinth вместе со всем, что ему нужно. Убрать можно в окне «{ history-title }».
speed-turn-on = Включить
    .tip = Он уже есть, только выключен. Включу его.
# $n: how many mods.
speed-install-all = Поставить все: { $n }
    .tip = Скачаю их с Modrinth вместе со всем, что им нужно. Вернуть всё как было — одной кнопкой в окне «{ history-title }».

# What each mod does.
speed-mod-sodium = Рисует мир намного быстрее. Обычно даёт больше всего кадров в секунду.
speed-mod-embeddium = Рисует мир намного быстрее. Это Sodium для Forge и NeoForge.
speed-mod-lithium = Ускоряет сам мир: мобов, механизмы, физику. В игре ничего не меняется.
speed-mod-canary = Ускоряет сам мир: мобов, механизмы, физику. Это Lithium для Forge.
speed-mod-ferritecore = Игре нужно меньше памяти.
speed-mod-modernfix = Игра запускается быстрее и берёт меньше памяти.
speed-mod-immediatelyfast = Быстрее рисует надписи, значки и предметы на экране и в меню.
speed-mod-entityculling = Не рисует мобов и сундуки, которых не видно за стенами.
speed-mod-moreculling = Не рисует стороны блоков, которых всё равно не видно: например, внутри листвы.
speed-mod-dynamicfps = Когда игра свёрнута или ты в другом окне, она почти не нагружает компьютер.
speed-mod-badoptimizations = Убирает лишнюю работу: с небом, светом и картами в руках.
speed-mod-c2me = Быстрее создаёт и загружает новые места мира.
speed-mod-scalablelux = Быстрее считает свет, поэтому мир загружается быстрее.
# Only on a Mac: Slipstream, and GLA (part of whose code is closed).
speed-mod-slipstream = Быстрее выводит готовые кадры на экран Мака.
speed-mod-gla = Даёт игре OpenGL 4.6 вместо старой версии 4.1 от Apple: его просят сложные шейдеры и моды вроде Voxy. Часть его кода закрыта: автор её не публикует.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Дальность прорисовки
# $render, $sim: chunks now.
speed-distance-now = Сейчас: прорисовка — { $render } { $render ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }, симуляция — { $sim } { $sim ->
        [one] чанк
        [few] чанка
       *[many] чанков
    }
speed-distance-about = Прорисовка — как далеко видно мир. Симуляция — как далеко вокруг тебя мир живёт: растут растения, ходят мобы. Чем меньше, тем легче компьютеру.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = У компьютера { $gb } ГБ памяти. Ему по силам прорисовка { $render } и симуляция { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Прорисовка и так меньше: увеличивать её Modivi не будет.
       *[sim] Симуляция и так меньше: увеличивать её Modivi не будет.
    }
speed-distance-ok = Для компьютера с { $gb } ГБ памяти это в самый раз.
speed-distance-set = Поставить { $render } и { $sim }
    .tip = Туман станет ближе, а игра пойдёт быстрее. Вернуть можно в окне «{ history-title }».
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Когда памяти не хватает, игра замирает рывками или вылетает: тогда дай ей больше. Если хватает, лишняя игру не ускорит. { setup-memory-hint }
speed-no-file = У игры ещё нет своих настроек. Запусти её хоть раз — и здесь можно будет поменять дальность.
speed-next-start = Игра подхватит изменения, когда запустится в следующий раз. Любое из них можно вернуть в окне «{ history-title }».
