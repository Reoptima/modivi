# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Підсумки світу
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } — { $to } { $year } р.
       *[no] { $from } { $since } р. — { $to } { $year } р.
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] досягнення
        [few] досягнення
       *[many] досягнень
    } { $mods ->
        [yes] у грі та модах
       *[no] у грі
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Хвилин у світі
           *[hours] Годин у світі
        }
        [way] Пройдено
        [foot] Пішки
        [swum] Вплав
        [elytra] На елітрах
        [horse] На коні
        [boat] На човні
        [rail] У вагонетці
        [mined] Видобуто блоків
        [diamonds] Видобуто діамантової руди
        [mobs] Переможено мобів
        [deaths] Смертей
        [jumps] Стрибків
        [bred] Розведено тварин
        [fish] Спіймано риби
        [trades] Угод із селянами
       *[slept] Ночей у ліжку
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } км
recap-m = { $n } м
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] хвилина у світі
                [few] хвилини у світі
               *[many] хвилин у світі
            }
           *[hours] { $n ->
                [one] година у світі
                [few] години у світі
               *[many] годин у світі
            }
        }
        [way] { $unit ->
            [km] км пройдено
           *[m] м пройдено
        }
        [foot] { $unit ->
            [km] км пішки
           *[m] м пішки
        }
        [swum] { $unit ->
            [km] км вплав
           *[m] м вплав
        }
        [elytra] { $unit ->
            [km] км на елітрах
           *[m] м на елітрах
        }
        [horse] { $unit ->
            [km] км на коні
           *[m] м на коні
        }
        [boat] { $unit ->
            [km] км на човні
           *[m] м на човні
        }
        [rail] { $unit ->
            [km] км у вагонетці
           *[m] м у вагонетці
        }
        [mined] { $n ->
            [one] блок видобуто
            [few] блоки видобуто
           *[many] блоків видобуто
        }
        [diamonds] { $n ->
            [one] діамантову руду видобуто
            [few] діамантові руди видобуто
           *[many] діамантових руд видобуто
        }
        [mobs] { $n ->
            [one] моба переможено
            [few] моби переможено
           *[many] мобів переможено
        }
        [deaths] { $n ->
            [one] смерть
            [few] смерті
           *[many] смертей
        }
        [jumps] { $n ->
            [one] стрибок
            [few] стрибки
           *[many] стрибків
        }
        [bred] { $n ->
            [one] тварину розведено
            [few] тварини розведено
           *[many] тварин розведено
        }
        [fish] { $n ->
            [one] рибу спіймано
            [few] риби спіймано
           *[many] риб спіймано
        }
        [trades] { $n ->
            [one] угода із селянами
            [few] угоди із селянами
           *[many] угод із селянами
        }
       *[slept] { $n ->
            [one] ніч у ліжку
            [few] ночі в ліжку
           *[many] ночей у ліжку
        }
    }

## The window: what is on the picture

recap-numbers = Цифри
recap-numbers-none = Гра ще нічого не нарахувала цьому гравцеві. Цифри з’являться після перших хвилин у світі.
recap-feats-none = У цього гравця поки немає досягнень.
# Over the list. $most: no more find room on the picture.
recap-picked = Вибрано { $n } з { $most }
recap-picked-all = Вибрано { $most } з { $most }, більше не вміститься
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Тло
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Дім
        [start] Точка появи
        [loved] Улюблене місце
        [last] Останнє місце
       *[map] Мапа
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] біля твого ліжка
           *[no] біля ліжка гравця
        }
        [start] де починається світ
        [last] { $you ->
            [yes] місце твого виходу зі світу
           *[no] де гравець вийшов зі світу
        }
        [map-home] згори, навколо дому
       *[map] згори
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] тут ти проводиш найбільше часу
       *[no] тут були найдовше
    }
recap-own = Вибрати краєвид…
recap-own-about = відкрити світ і знайти його
recap-shot = Знімок із гри…
recap-shot-about = зроблений клавішею F2
# The same place from another side.
recap-other = Інший ракурс
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Світанок
        [day] День
        [dusk] Захід сонця
       *[night] Ніч
    }
# For a screen reader: the button above.
recap-hour-is = Час доби: { $hour }
recap-looking = Шукаємо гарний краєвид…
recap-drawing = Малюємо краєвид…
recap-no-3d = Відеокарта не може намалювати цей світ у 3D, тому тлом може бути мапа або знімок із гри.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Не вдалося відкрити цей знімок: { $error }
recap-shot-kind = це не картинка PNG або JPG
recap-shot-big = картинка завелика
# The title of the system's window that picks a file.
recap-shot-pick = Знімок із гри

## Finding a view oneself, in the world's 3D map

recap-own-hint = Знайди краєвид, який тобі подобається. На картинку потрапить те, що всередині рамки.
recap-own-take = Взяти цей краєвид
recap-own-leave = Повернутися без нього

## Done with it

recap-copy = Скопіювати
recap-copied = Картинку скопійовано: її можна вставити в чат.
recap-save = Зберегти картинку
# $file: the picture's name.
recap-saved = Картинка в «Завантаженнях»: { $file }
recap-save-failed = Не вдалося зберегти картинку: { $error }
recap-show = Показати в теці
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Картинка. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Підсумки світу
