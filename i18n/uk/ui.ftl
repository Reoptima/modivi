ui-tag-beta = {" "}(бета)
ui-tag-alpha = {" "}(альфа)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } і ще { $rest }
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, оновлення: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Стане доступна через { $n } { $n ->
        [one] секунду
        [few] секунди
       *[many] секунд
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Зачекай ще { $n } { $n ->
        [one] секунду
        [few] секунди
       *[many] секунд
    }: кнопка спрацює, коли смужка на ній заповниться.
ui-waiting = Зачекай трохи
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = Можна й клавішами: Alt + стрілка вліво. Або бічною кнопкою миші «назад».

ui-failed-start = Не вдалося

ui-category-adventure = Пригоди
ui-category-cursed = Незвичайне
ui-category-decoration = Декор
ui-category-economy = Економіка
ui-category-equipment = Спорядження
ui-category-food = Їжа
ui-category-game-mechanics = Ігрові механіки
ui-category-library = Бібліотеки
ui-category-magic = Магія
ui-category-management = Керування
ui-category-minigame = Міні-ігри
ui-category-mobs = Моби
ui-category-optimization = Оптимізація
ui-category-social = Спілкування
ui-category-storage = Зберігання
ui-category-technology = Технології
ui-category-transportation = Пересування
ui-category-utility = Утиліти
ui-category-worldgen = Генерація світу

ui-sides-both-optional = у грі; на сервері — за бажанням
ui-sides-both = і в грі, і на сервері
ui-sides-client = тільки в грі: [клієнтський мод](term-client-mod)
ui-sides-server = тільки на сервері: [серверний мод](term-server-mod)
ui-sides-client-plain = тільки в грі
ui-sides-server-plain = тільки на сервері

ui-count-millions = { $whole },{ $tenth } млн
ui-count-thousands = { $n } тис.
ui-thousands = {"\u00A0"}

ui-size-gb = { $whole },{ $tenth } ГБ
ui-size-mb = { $n } МБ
ui-size-kb = { $n } КБ

ui-day = { $day } { $month ->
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
        [12] грудня
       *[other] {""}
    }

ui-ago-now = щойно
ui-ago-minutes = { $n } { $n ->
        [one] хвилину
        [few] хвилини
       *[many] хвилин
    } тому
ui-ago-hours = { $n } { $n ->
        [one] годину
        [few] години
       *[many] годин
    } тому
ui-ago-days = { $n } { $n ->
        [one] день
        [few] дні
       *[many] днів
    } тому

ui-files = { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }

ui-size-mb-tenths = { $whole },{ $tenth } МБ
ui-retry = Повторити
ui-details = Подробиці
ui-copy = Скопіювати

ui-wait-skip = Більше не чекати
    .tip = Кнопка натискатиметься одразу, а питання залишиться. Повернути очікування можна в «{ setup-title }».
