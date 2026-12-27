# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Чорна
        [cat-black] Чорно-біла
        [cat-british_shorthair] Британська
        [cat-calico] Триколірна
        [cat-jellie] Джеллі
        [cat-persian] Перська
        [cat-ragdoll] Регдол
        [cat-red] Руда
        [cat-siamese] Сіамська
        [cat-tabby] Смугаста
        [cat-white] Біла
        [wolf-ashen] Попелястий
        [wolf-black] Чорний
        [wolf-chestnut] Каштановий
        [wolf-pale] Блідий
        [wolf-rusty] Рудуватий
        [wolf-snowy] Сніжний
        [wolf-spotted] Плямистий
        [wolf-striped] Смугастий
        [wolf-woods] Лісовий
        [frog-cold] Холодна
        [frog-temperate] Помірна
        [frog-warm] Тепла
       *[other] { $name }
    }

## The tab

advancements-reading = Читаємо досягнення гри та модів…
advancements-lost = Не знайшлося файлу гри, а назви й умови досягнень лежать у ньому. Запусти гру один раз і відкрий світ знову.
advancements-old = У цій версії гри таких досягнень ще немає: вони з’явилися у версії 1.12.
advancements-empty = У цій грі немає жодного досягнення з назвою.
advancements-page-left = Що залишилося
advancements-page-days = Історія
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Підсумки світу…
    .tip = Картинка на згадку або для друзів: краєвид із цього світу, цифри й досягнення.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Чиї досягнення: { $name }
advancements-you = це ти
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Інші гравці

## The tiles and the lists

advancements-all = Усе разом
advancements-of = { $n } з { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = ще { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }
advancements-rest = ще { $n }
advancements-nearly = Майже готово
advancements-nearly-none = Поки нічого не розпочато. Вибери вгорі гру або мод, щоб побачити все, чого можна досягти.
advancements-hidden = Прихованих досягнень: { $n }. Гра покаже їх, коли їх буде отримано.
advancements-unknown = Ще { $n } { $n ->
        [one] досягнення отримано, але його назви
        [few] досягнення отримано, але їхніх назв
       *[many] досягнень отримано, але їхніх назв
    } тут немає: мабуть, { $n ->
        [one] воно з мода, якого
        [few] вони з модів, яких
       *[many] вони з модів, яких
    } зараз немає у грі.

## One advancement

advancements-done = отримано
advancements-done-on = отримано { $date }
advancements-date = { $date } { $year } р.
advancements-not-yet = ще ні
advancements-left = залишилося { $n }
advancements-found = Готово { $n } з { $all }
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Бракує: { $names }
advancements-lacking = Чого бракує
advancements-any = Підійде будь-що
advancements-or = { $a } або { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } або ще { $n } на вибір
advancements-show = Показати
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] треба з’їсти
        [beat] треба перемогти
        [breed] треба розвести
        [tame] треба приручити
        [get] треба здобути
        [make] треба зробити
        [put] треба поставити
       *[visit] треба відвідати
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    } { $dir ->
        [n] на північ
        [ne] на північний схід
        [e] на схід
        [se] на південний схід
        [s] на південь
        [sw] на південний захід
        [w] на захід
       *[nw] на північний захід
    }
advancements-land-here = зовсім поруч
advancements-land-seen = є на розвіданій землі
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = на розвіданій землі немає
advancements-land-under = під землею, на мапі не видно
advancements-land-looking = шукаємо на мапі…
advancements-fair = «Чесна гра» ввімкнена: шукаємо лише там, де вже бували гравці.

## The days

advancements-days-none = Тут з’являться дні, коли досягнення отримано.
advancements-day = { $n } { $n ->
        [one] досягнення
        [few] досягнення
       *[many] досягнень
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] січня
        [2] лютого
        [3] березня
        [4] квітня
        [5] травня
        [6] червня
        [7] липня
        [8] серпня
        [9] вересня
        [10] жовтня
        [11] листопада
       *[12] грудня
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] понеділок
        [2] вівторок
        [3] середа
        [4] четвер
        [5] п’ятниця
        [6] субота
       *[7] неділя
    }
