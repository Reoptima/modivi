# Texts of src/world/things.rs, things_view.rs and find.rs: things, traders and mobs found in a world.

world_things-group-things = Вещи
world_things-group-traders = Торговцы
world_things-group-mobs = Мобы
# A thing with its enchantments, or one of them.
world_things-with = { $name } ({ $what })
# A mob or a chest with a name a player gave it: $kind is what it is.
world_things-named = { $name } ({ $kind })
# How many of a thing there are, in how many places.
world_things-count = { $n } шт. · { $places } { $places ->
        [one] место
        [few] места
       *[many] мест
    }
world_things-traders = { $n } { $n ->
        [one] торговец
        [few] торговца
       *[many] торговцев
    }
world_things-at-player = У игрока { $name }
world_things-at-ender = Эндер-сундук игрока { $name }
world_things-at-ground = На земле
world_things-at-mob = У моба: { $name }
# A villager: its profession and its level, as the game names them.
world_things-at-trader = { $work }, { $level }
world_things-at-zombie = Зомби: { $work }, { $level }
# A place with how many of the thing are there.
world_things-place-n = { $place }: { $n } шт.
world_things-deep = Лежит внутри другой вещи: в шалкере, мешке или рюкзаке.
world_things-to-map = На карте
world_things-to-3d = В 3D
world_things-open = Открыть
world_things-goods = Товары
world_things-lit = { $name } · { $n } шт.
# Over a badge that stands for several places.
world_things-here = Здесь мест: { $n }
world_things-click = Щёлкни — открыть
world_things-gone = Здесь этого уже нет
# A mob one rides (src/world/mob/ride.rs): how fast it goes, in blocks a second; how high a full jump takes it, in blocks;
# its bag. $whole and $tenth: the number before and after the decimal sign.
world_things-ride-speed = { $whole },{ $tenth } блока/с
world_things-ride-jump = { $whole },{ $tenth } блока
world_things-ride-bag = { $n } { $n ->
    [one] место
    [few] места
   *[many] мест
}
# A camel: walking, then running.
world_things-ride-speed-run = { $speed }, бегом { $run }
# Parts of one line about it, put together with dots: "12,4 блока/с · прыжок 4,6 блока · здоровье 21".
world_things-ride-line-jump = прыжок { $jump }
world_things-ride-line-health = здоровье { $n }
world_things-ride-line-bag = сумка { $bag }
# The card: a line each, a bar beside the number.
world_things-ride-speed-label = Скорость
world_things-ride-jump-label = Прыжок
    .tip = Высота полного прыжка. Стену чуть ниже лошадь перепрыгнет, но уже на спуске.
world_things-ride-health-label = Здоровье
world_things-ride-bag-label = Сумка
# Under the bars. $best: the best numbers, as in the line above ("14,6 блока/с, прыжок 5,9 блока, здоровье 30").
world_things-ride-best = Полоска — насколько близко к лучшему в игре: { $best }
world_things-ride-llama = Ламой нельзя править, поэтому скорости и прыжка нет
# For a screen reader: a bar. "Скорость: 12,4 блока/с из 14,6 блока/с".
world_things-ride-meter = { $what }: { $value } из { $best }
# For a screen reader: a number without a bar. "Здоровье: 32".
world_things-ride-value = { $what }: { $value }
# The line under a kind of mobs one rides in the list: which of them first (src/world/ride_view.rs).
world_things-ride-first = Сначала:
world_things-ride-near = ближние
world_things-ride-fast = быстрые
world_things-ride-high = прыгучие
world_things-ride-roomy = вместительные
# The same line in one, for a screen reader: "Сначала: быстрые".
world_things-ride-order = Сначала: { $way }
