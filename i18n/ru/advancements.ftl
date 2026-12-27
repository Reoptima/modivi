# Texts of src/world/advancements: «Достижения» of a world's window.

# A kind of cat, wolf or frog: the game has no names for them. $look: the mob and its look, $name: the same made readable (for a mod's).
advancements-look = { $look ->
        [cat-all_black] Чёрная
        [cat-black] Чёрно-белая
        [cat-british_shorthair] Британская
        [cat-calico] Трёхцветная
        [cat-jellie] Джелли
        [cat-persian] Персидская
        [cat-ragdoll] Рэгдолл
        [cat-red] Рыжая
        [cat-siamese] Сиамская
        [cat-tabby] Полосатая
        [cat-white] Белая
        [wolf-ashen] Пепельный
        [wolf-black] Чёрный
        [wolf-chestnut] Каштановый
        [wolf-pale] Бледный
        [wolf-rusty] Рыжеватый
        [wolf-snowy] Снежный
        [wolf-spotted] Пятнистый
        [wolf-striped] Полосатый
        [wolf-woods] Лесной
        [frog-cold] Холодная
        [frog-temperate] Умеренная
        [frog-warm] Тёплая
       *[other] { $name }
    }

## The tab

advancements-reading = Читаем достижения игры и модов…
advancements-lost = Не нашлось файла игры, а названия и условия достижений лежат в нём. Запусти игру один раз и открой мир снова.
advancements-old = В этой версии игры достижений в таком виде ещё нет: они появились в версии 1.12.
advancements-empty = В этой игре нет ни одного достижения с названием.
advancements-page-left = Что осталось
advancements-page-days = История
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Итоги мира…
    .tip = Картинка на память или для друзей: вид из этого мира, цифры и достижения.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Чьи достижения: { $name }
advancements-you = это ты
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Другие игроки

## The tiles and the lists

advancements-all = Всё вместе
advancements-of = { $n } из { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = ещё { $n } { $n ->
        [one] мод
        [few] мода
       *[many] модов
    }
advancements-rest = ещё { $n }
advancements-nearly = Почти готово
advancements-nearly-none = Пока ничего не начато. Выбери наверху игру или мод, чтобы увидеть всё, что можно достичь.
advancements-hidden = Скрытых достижений: { $n }. Игра покажет их, когда они будут получены.
advancements-unknown = Ещё { $n } { $n ->
        [one] достижение получено, но его названия
        [few] достижения получены, но их названий
       *[many] достижений получено, но их названий
    } здесь нет: наверное, { $n ->
        [one] оно из мода, которого
       *[other] они из модов, которых
    } сейчас нет в игре.

## One advancement

advancements-done = получено
advancements-done-on = получено { $date }
advancements-date = { $date } { $year } г.
advancements-not-yet = ещё нет
advancements-left = осталось { $n }
advancements-found = Готово { $n } из { $all }
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Не хватает: { $names }
advancements-lacking = Чего не хватает
advancements-any = Подойдёт любое
advancements-or = { $a } или { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } или ещё { $n } на выбор
advancements-show = Показать
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] нужно съесть
        [beat] нужно победить
        [breed] нужно развести
        [tame] нужно приручить
        [get] нужно раздобыть
        [make] нужно сделать
        [put] нужно поставить
       *[visit] нужно побывать
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    } { $dir ->
        [n] на север
        [ne] на северо-восток
        [e] на восток
        [se] на юго-восток
        [s] на юг
        [sw] на юго-запад
        [w] на запад
       *[nw] на северо-запад
    }
advancements-land-here = совсем рядом
advancements-land-seen = есть на разведанной земле
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = на разведанной земле нет
advancements-land-under = под землёй, на карте не видно
advancements-land-looking = ищем на карте…
advancements-fair = «Честная игра» включена: ищем только там, где уже бывали игроки.

## The days

advancements-days-none = Здесь появятся дни, когда достижения получены.
advancements-day = { $n } { $n ->
        [one] достижение
        [few] достижения
       *[many] достижений
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] января
        [2] февраля
        [3] марта
        [4] апреля
        [5] мая
        [6] июня
        [7] июля
        [8] августа
        [9] сентября
        [10] октября
        [11] ноября
       *[12] декабря
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] понедельник
        [2] вторник
        [3] среда
        [4] четверг
        [5] пятница
        [6] суббота
       *[7] воскресенье
    }
