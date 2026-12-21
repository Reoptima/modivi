# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Кольори мапи
world_layers-colors-blocks = Блоки
    .tip = Світ згори, як його видно з висоти: трава, вода, пісок, сніг.
world_layers-colors-time = Де були гравці
    .tip = Що тепліший колір, то довше тут були гравці. Сірі місця — там ніхто не затримувався.
world_layers-colors-age = Коли тут були гравці
    .tip = Лише місця, де були гравці: світлі — нещодавно, темні — давно (за днем, коли гра востаннє зберігала місце). Де ніхто не затримувався — сірі.
world_layers-colors-size = Місце на диску
    .tip = Скільки місця на диску займає кожен чанк. Найяскравіші — найважчі.
world_layers-colors-edges = Недобудовані краї
    .tip = Помаранчеві чанки гра лише почала створювати: на краю світу, де хтось пройшов чи пролетів повз. Їх можна прибрати без втрат — гра доробить їх, коли туди прийдуть.
world_layers-colors-biome = Біоми
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = Поверх мапи
world_layers-layer-marks = Гравці
world_layers-layer-more-marks = Ліжка, смерті й мітки
world_layers-layer-opened = Відкриті скрині
    .tip = Скрині й діжки, які гравці відкрили й спорожнили: сліди того, що вони тут були. Число праворуч — у скількох чанках вони є.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Видно лише ті, що на висоті Y { $y }
world_layers-layer-deep = Підземні споруди
    .tip = Шахти, стародавні міста, цитаделі та інші споруди під землею, пунктиром. У зрізі видно лише споруди на його висоті — з цією позначкою і без неї.
world_layers-layer-spawners = Породжувачі монстрів
    .tip = Темні клітки: місця, де з’являються моби. Видно, коли мапу наближено.
world_layers-layer-finds = { world-finds }
world_layers-more = Ще
    .tip = Рідше потрібне: відкриті скрині, підземні споруди, породжувачі монстрів.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Приховано в чесній грі
# The game's keys, as switches under «Ещё».
world_layers-f3 = Докладно біля вказівника (F3)
    .tip = Як екран налагодження в грі (F3): координати блока, чанк, файл регіону й біом біля вказівника.
world_layers-borders = Межі чанків (F3+G)
    .tip = Як F3+G у грі: сітка чанків і рамки регіонів за будь-якого масштабу.
world_layers-in-chunks = Число праворуч — у скількох чанках вони є.
world_layers-closer = Наблизь мапу, щоб побачити
world_layers-legend-little = Мало
world_layers-legend-much = Довго
world_layers-legend-nobody = Тут ніхто не затримувався
world_layers-age-nobody = Тут поки ніхто не затримувався.
world_layers-legend-edge = Недобудовані чанки
world_layers-recent =
    { $days ->
        [7] Лише де були за останній тиждень
        [30] Лише де були за останній місяць
        [90] Лише де були за останні 3 місяці
        [180] Лише де були за останні пів року
        [365] Лише де були за останній рік
       *[all] Усі місця, де хтось був
    }
    .tip = Посунь ліворуч, щоб бачити лише недавні місця. Решта стане сірою.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] чанк
        [few] чанки
       *[many] чанків
    }
world_layers-biome-more = І ще { $n } { $n ->
        [one] біом
        [few] біоми
       *[many] біомів
    }
world_layers-biome-less = Згорнути
world_layers-picture = Зберегти мапу картинкою (F2)
    .tip = Уся мапа цього виміру в кольорах, вибраних зараз, — картинкою в «Завантаження».
world_layers-picture-saving = Зберігаю картинку…
world_layers-picture-saved = Картинка в «Завантаженнях»: { $file }
world_layers-picture-none = Тут поки нічого зберігати.
world_layers-picture-failed = Картинку зберегти не вдалося: { $error }
world_layers-bare = Сховати все поверх мапи (F1)
    .tip = Як F1 у грі: усе поверх мапи сховається, залишиться сама мапа. Повернути — F1, Esc або кнопка в куті мапи.

## Under the pointer
world_layers-spawner = Породжувач монстрів, висота { $y }
world_layers-group = { $name } і ще { $n } { $n ->
        [one] споруда
        [few] споруди
       *[many] споруд
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Інші: { $n }
world_layers-group-zoom = Натисни — мапа наблизиться, і в кожної буде свій значок

world_layers-layer-traders = { world_things-group-traders }
    .tip = Селяни, які торгують, і мандрівні торговці. Клацни на значок — покажу торги.
world_layers-layer-pets = Моби з іменем і улюбленці
    .tip = Моби з біркою та приручені
