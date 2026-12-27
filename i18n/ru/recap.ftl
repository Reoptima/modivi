# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Итоги мира
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $since: its year; $to: the day they last played, $year: its year. $same: yes, both
# are of one year, which is then written once, by the day this language puts it with.
recap-days = { $same ->
        [yes] { $from } — { $to } { $year } г.
       *[no] { $from } { $since } г. — { $to } { $year } г.
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] достижение
        [few] достижения
       *[many] достижений
    } { $mods ->
        [yes] в игре и модах
       *[no] в игре
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Минут в мире
           *[hours] Часов в мире
        }
        [way] Пройдено
        [foot] Пешком
        [swum] Вплавь
        [elytra] На элитрах
        [horse] На лошади
        [boat] На лодке
        [rail] В вагонетке
        [mined] Добыто блоков
        [diamonds] Добыто алмазной руды
        [mobs] Побеждено мобов
        [deaths] Смертей
        [jumps] Прыжков
        [bred] Выведено животных
        [fish] Поймано рыбы
        [trades] Сделок с крестьянами
       *[slept] Ночей в кровати
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } км
recap-m = { $n } м
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] минута в мире
                [few] минуты в мире
               *[many] минут в мире
            }
           *[hours] { $n ->
                [one] час в мире
                [few] часа в мире
               *[many] часов в мире
            }
        }
        [way] { $unit ->
            [km] км пройдено
           *[m] м пройдено
        }
        [foot] { $unit ->
            [km] км пешком
           *[m] м пешком
        }
        [swum] { $unit ->
            [km] км вплавь
           *[m] м вплавь
        }
        [elytra] { $unit ->
            [km] км на элитрах
           *[m] м на элитрах
        }
        [horse] { $unit ->
            [km] км на лошади
           *[m] м на лошади
        }
        [boat] { $unit ->
            [km] км на лодке
           *[m] м на лодке
        }
        [rail] { $unit ->
            [km] км в вагонетке
           *[m] м в вагонетке
        }
        [mined] { $n ->
            [one] блок добыт
            [few] блока добыто
           *[many] блоков добыто
        }
        [diamonds] { $n ->
            [one] алмазная руда добыта
            [few] алмазные руды добыто
           *[many] алмазных руд добыто
        }
        [mobs] { $n ->
            [one] моб побеждён
            [few] моба побеждено
           *[many] мобов побеждено
        }
        [deaths] { $n ->
            [one] смерть
            [few] смерти
           *[many] смертей
        }
        [jumps] { $n ->
            [one] прыжок
            [few] прыжка
           *[many] прыжков
        }
        [bred] { $n ->
            [one] животное выведено
            [few] животных выведено
           *[many] животных выведено
        }
        [fish] { $n ->
            [one] рыба поймана
            [few] рыбы поймано
           *[many] рыб поймано
        }
        [trades] { $n ->
            [one] сделка с крестьянами
            [few] сделки с крестьянами
           *[many] сделок с крестьянами
        }
       *[slept] { $n ->
            [one] ночь в кровати
            [few] ночи в кровати
           *[many] ночей в кровати
        }
    }

## The window: what is on the picture

recap-numbers = Цифры
recap-numbers-none = Игра ещё ничего не насчитала этому игроку. Цифры появятся после первых минут в мире.
recap-feats-none = У этого игрока пока нет достижений.
# Over the list. $most: no more find room on the picture.
recap-picked = Выбрано { $n } из { $most }
recap-picked-all = Выбрано { $most } из { $most }, это всё, что поместится
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Фон
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Дом
        [start] Точка появления
        [loved] Любимое место
        [last] Последнее место
       *[map] Карта
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] у твоей кровати
           *[no] у кровати игрока
        }
        [start] где начинается мир
        [last] { $you ->
            [yes] где ты вышел из мира
           *[no] где игрок вышел из мира
        }
        [map-home] сверху, вокруг дома
       *[map] сверху
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] здесь ты был дольше всего
       *[no] здесь были дольше всего
    }
recap-own = Выбрать самому…
recap-own-about = открыть мир и найти вид
recap-shot = Снимок из игры…
recap-shot-about = сделанный клавишей F2
# The same place from another side.
recap-other = Другой ракурс
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Рассвет
        [day] День
        [dusk] Закат
       *[night] Ночь
    }
# For a screen reader: the button above.
recap-hour-is = Время суток: { $hour }
recap-looking = Ищем красивый вид…
recap-drawing = Рисуем вид…
recap-no-3d = Видеокарта не может нарисовать этот мир в 3D, поэтому фоном может быть карта или снимок из игры.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Не получилось открыть этот снимок: { $error }
recap-shot-kind = это не картинка PNG или JPG
recap-shot-big = картинка слишком большая
# The title of the system's window that picks a file.
recap-shot-pick = Снимок из игры

## Finding a view oneself, in the world's 3D map

recap-own-hint = Найди вид, который тебе нравится. На картинку попадёт то, что внутри рамки.
recap-own-take = Взять этот вид
recap-own-leave = Вернуться без него

## Done with it

recap-copy = Скопировать
recap-copied = Картинка скопирована: её можно вставить в чат.
recap-save = Сохранить картинку
# $file: the picture's name.
recap-saved = Картинка сохранена в «Загрузки»: { $file }
recap-save-failed = Не получилось сохранить картинку: { $error }
recap-show = Показать в папке
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Картинка. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Итоги мира
