# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Портали
    .tip = Портали в Незер і назад. Число праворуч — скільки їх. Клацни на портал на мапі — покажу, куди він веде.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Портал у Незер
        [overworld] Портал у Верхній світ
       *[other] Портал Незеру
    }
world_portal-looking = Дивлюся, куди веде портал…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Пара в Незері — біля x { $x }, z { $z }
       *[overworld] Пара у Верхньому світі — біля x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Там уже є портал: x { $x }, z { $z } — гра приведе до нього
world_portal-none = Поруч порталу немає: гра збудує новий
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] У Незері ще ніхто не був. Коли зайдеш у цей портал, гра збудує пару біля x { $x }, z { $z }
       *[overworld] У Верхньому світі ще ніхто не був. Коли зайдеш у цей портал, гра збудує пару біля x { $x }, z { $z }
    }
world_portal-show = Показати
    .tip = { $to ->
        [nether] Відкрити Незер на цьому місці
       *[overworld] Відкрити Верхній світ на цьому місці
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] У Незері це місце — біля x { $x }, z { $z }
       *[overworld] У Верхньому світі це місце — біля x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Сюди веде портал із Верхнього світу
       *[nether] Сюди веде портал із Незеру
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Тут гра шукає портал: на { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    } у кожен бік
world_portal-taken = Гра приведе до цього порталу

## More of a portal in a chunk's card
world_portal-gone = Порталу тут уже немає: його зламали після того, як Modivi прочитав мапу.
world_portal-one = Портал біля x { $x }, y { $y }, z { $z }
world_portal-unseen = Гра не бачить цього порталу: у записах світу його немає. Так буває після правки світу програмами. Погаси його й запали знову — тоді гра побачить.
world_portal-either = Там два однаково близькі портали: гра візьме будь-який із них
world_portal-depends = Залежить від того, де станеш у порталі:
world_portal-way = { $end ->
        [west] біля західного краю —
        [east] біля східного краю —
        [north] біля північного краю —
        [south] біля південного краю —
       *[some] в одній із частин —
    } { $what ->
        [place] до порталу на місці
        [own] до твого нового порталу
        [portal] до порталу біля x { $x }, y { $y }, z { $z }
        [either] до одного з двох однаково близьких порталів біля x { $x }, y { $y }, z { $z }
       *[new] гра збудує новий біля x { $x }, z { $z }
    }
world_portal-mine = Приберу
world_portal-mine-place = Твій портал
world_portal-mine-new = Твій новий портал

## «Где строить портал», the planner
world_portal-plan = Де будувати портал
    .tip = Покажу, де збудувати портал, щоб він вів туди й назад — однією парою
world_portal-plan-off = Портали в Незер ведуть лише між Верхнім світом і Незером: Енд і виміри модів Modivi не рахує
world_portal-done = Готово
    .tip = Закрити «{ world_portal-plan }» (Esc)
world_portal-at = { $side ->
        [nether] Портал у Незері
       *[overworld] Портал у Верхньому світі
    }
world_portal-field = { $of ->
        [own] Твій новий портал, { $k }
       *[place] Місце, { $k }
    }
world_portal-field-y = Висота ніг у порталі — нижній ряд прорізу, як Y на екрані F3
world_portal-copy = Скопіювати
world_portal-copied = Скопійовано
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Або вибери портал
world_portal-pick-row = x { $x }, z { $z } — { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }
world_portal-ready = Готовий портал { $w } × { $h }, уздовж { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Від гравця — { $nether } { $nether ->
                [one] блок
                [few] блоки
               *[many] блоків
            } Незером; у Верхньому світі це { $walk }
           *[spawn] Від точки появи — { $nether } { $nether ->
                [one] блок
                [few] блоки
               *[many] блоків
            } Незером; у Верхньому світі це { $walk }
        }
       *[overworld] { $from ->
            [player] Від гравця — { $walk } { $walk ->
                [one] блок
                [few] блоки
               *[many] блоків
            } пішки або близько { $nether } через Незер
           *[spawn] Від точки появи — { $walk } { $walk ->
                [one] блок
                [few] блоки
               *[many] блоків
            } пішки або близько { $nether } через Незер
        }
    }
world_portal-there-side = { $side ->
        [nether] У Незері
       *[overworld] У Верхньому світі
    }
world_portal-build = Будуй портал тут: x { $x }, y { $y }, z { $z }
world_portal-square = [Де гра шукає](term-portal-search): квадрат { $n } × { $n } навколо цієї точки, на будь-якій висоті
world_portal-empty = Порталів тут немає — гра збудує новий поруч із точкою
world_portal-row = Портал біля x { $x }, y { $y }, z { $z } — { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    } { $to ->
        [place] до місця
       *[point] до точки
    }{ $taken ->
        [yes] , гра візьме його
       *[no] {""}
    }
world_portal-break = Приберу
    .tip = Порахую так, ніби цього порталу немає, і напишу, як його прибрати
world_portal-own = Збудую свій тут
    .tip = Додам у план новий портал 2 × 3 у рамці 4 × 5 біля цієї точки. Його місце можна поправити полями або кнопкою «{ world_portal-own-elsewhere }».
world_portal-along = Уздовж { $axis }
world_portal-floor-fair = Там ще ніхто не був — яка там підлога, Modivi не показує в чесній грі
world_portal-floor-here = Стоїть на підлозі: Y { $y }
world_portal-floor = Підлога поруч: Y { $y } — на { $n } { $way ->
        [higher] вище
       *[lower] нижче
    } за точку
world_portal-floor-set = Поставити на підлогу
world_portal-floor-none = Поруч із точкою підлоги немає
world_portal-lava = Під цим місцем лава
world_portal-show-there = { $side ->
        [nether] Показати в Незері
       *[overworld] Показати у Верхньому світі
    }
world_portal-show-place = Показати місце
world_portal-failed = Не вдалося прочитати світ — спробую ще раз
world_portal-to-there = Туди: { $what ->
        [place] до порталу на місці
        [own] до твого нового порталу
        [portal] до порталу біля x { $x }, y { $y }, z { $z }
        [either] до одного з двох однаково близьких порталів біля x { $x }, y { $y }, z { $z }
       *[new] гра збудує новий біля x { $x }, z { $z }
    }
world_portal-to-there-depends = Туди: залежить від того, де станеш у порталі
world_portal-back-from = З порталу біля x { $x }, y { $y }, z { $z }:
world_portal-back = Назад: { $what ->
        [place] сюди ж — пара сходиться
        [own] до твого нового порталу — це портал [в один бік](term-portal-one-way)
        [portal] до порталу біля x { $x }, y { $y }, z { $z } — це портал [в один бік](term-portal-one-way)
        [either] до одного з двох однаково близьких порталів біля x { $x }, y { $y }, z { $z } — це може бути портал [в один бік](term-portal-one-way)
       *[new] гра збудує новий біля x { $x }, z { $z } — це портал [в один бік](term-portal-one-way)
    }
world_portal-back-depends = Назад: залежить від того, де станеш у порталі
world_portal-pair-ok = Пара сходиться
world_portal-fix-build = Щоб пара зійшлася, збудуй свій портал рівно в x { $x }, y { $y }, z { $z }
world_portal-fix-break = Щоб пара зійшлася, прибери портал { $side ->
        [nether] у Незері
       *[overworld] у Верхньому світі
    } біля x { $x }, y { $y }, z { $z }
world_portal-fix-none = Одним кроком пару не звести: спробуй інше місце або прибери портали поруч
world_portal-changes = Ще зміниться:
world_portal-change = { $side ->
        [nether] Портал у Незері
       *[overworld] Портал у Верхньому світі
    } біля x { $x }, z { $z } вестиме { $will ->
        [place] до порталу на місці
        [own] до твого нового порталу
        [portal] до порталу біля x { $wx }, z { $wz }
        [new] до нового порталу, який збудує гра
       *[some] у різні місця — залежно від того, де станеш
    }, а не { $was ->
        [place] до порталу на місці
        [own] до твого нового порталу
        [portal] до порталу біля x { $ox }, z { $oz }
        [new] до нового порталу, який збудувала б гра
       *[some] у різні місця
    }
world_portal-note = Прибрати портал { $side ->
        [nether] у Незері
       *[overworld] у Верхньому світі
    } біля x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] Зараз до нього веде портал біля x { $px }, z { $pz }
        [here] За { $n } { $n ->
            [one] блок
            [few] блоки
           *[many] блоків
        } від місця
       *[near] За { $n } { $n ->
            [one] блок
            [few] блоки
           *[many] блоків
        } від точки, куди приведе твій портал
    }
world_portal-note-take = Візьми з собою кресало або заряд вогню і 10 блоків обсидіану. Якщо зламати портал на тому боці, дороги назад не буде, поки не запалиш новий.
world_portal-note-pick = Найшвидше рамку ламає діамантове або незеритове кайло — близько 9 секунд на блок; залізне — близько 40 секунд, рука — близько 4 хвилин. Зламай будь-який блок рамки, крім кута.
world_portal-note-order = Спершу збудуй і запали свій портал, потім ламай цей — тоді дорога назад є завжди.
world_portal-saved = Усе — як під час останнього збереження світу. Рахуються лише Верхній світ і Незер: Енд і виміри модів Modivi не рахує.
world_portal-live = Гра відкрита: вона зберігає світ раз на 5 хвилин, а у грі наодинці — ще й на паузі (Esc). Портал, який ти щойно запалив або зламав, Modivi побачить після збереження.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Один портал
world_portal-mode-road = Дорога через Незер
    .tip = Два місця Верхнього світу і дорога між ними через Незер: де будувати портали, скільки йти й куди
world_portal-route-end = { $n ->
        [1] Звідки
       *[other] Куди
    }
world_portal-route-at = { $built ->
        [yes] портал біля x { $x }, y { $y }, z { $z }
       *[no] новий портал біля x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Докладніше
    .tip = Відкрити це місце в «{ world_portal-mode-one }»: портали поруч, «{ world_portal-break }», підлога, що взяти з собою
world_portal-route-of = Місце { $n } дороги через Незер
world_portal-route-pair = { $how ->
        [ok] Пара сходиться: у Незері — біля x { $x }, y { $y }, z { $z }
        [own] Пара сходиться: у Незері — твій новий портал біля x { $x }, y { $y }, z { $z }
        [new] У Незері ще немає порталу: гра збудує новий не далі ніж за 16 блоків від x { $x }, y { $y }, z { $z }. Де саме, заздалегідь не сказати
        [cross] Пара не сходиться: у Незері гра приведе до порталу місця { $other } біля x { $x }, y { $y }, z { $z }
        [cross-back] Пара не сходиться: назад гра виведе до місця { $other }
        [back] Пара не сходиться: назад гра виведе до порталу біля x { $x }, y { $y }, z { $z } — це портал [в один бік](term-portal-one-way)
        [back-new] Пара не сходиться: назад гра збудує новий портал біля x { $x }, z { $z } — це портал [в один бік](term-portal-one-way)
        [either] У Незері — один із двох однаково близьких порталів біля x { $x }, y { $y }, z { $z }: який візьме гра, заздалегідь не сказати
       *[depends] Куди приведе портал, залежить від того, де станеш у ньому — дивись «{ world_portal-route-details }»
    }
world_portal-route-passed = { $far ->
        [yes] Твій новий портал гра не знайде: він далі ніж за 16 блоків від точки x { $x }, z { $z }
       *[no] Твій новий портал гра не візьме: портал біля x { $x }, y { $y }, z { $z } ближчий до точки
    }
world_portal-route-cross = Кінці переплутаються: квадрати, де гра шукає портали місць 1 і 2 у Незері, перетинаються.
world_portal-route-fragile = Квадрати пошуку місць 1 і 2 у Незері перетинаються. Поки стоїть портал місця { $n } у Незері, пари сходяться. Якщо його зламати, місце { $n } поведе до порталу місця { $other }.
world_portal-route-edge = { $way ->
        [there] Точка місця { $n } у Незері впирається в край світу: гра притисне її до краю.
       *[back] Зворотний шлях місця { $n } впирається в край світу: гра притисне точку до краю, і пара може не зійтися.
    }
world_portal-route-title = Дорога в Незері
world_portal-route-straight = Навпростець — { $n } { $n ->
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
    .tip = Повернися так, щоб на екрані F3 у рядку Facing перше число було близько { $yaw }. Назад — близько { $back }.
world_portal-route-height = { $way ->
        [up] Угору на { $n }
        [down] Униз на { $n }
       *[flat] Рівно
    }: портали в Незері на висоті { $a } і { $b }
world_portal-route-height-unknown = Висоту дороги дізнаємося, коли портали в Незері з’являться
world_portal-route-axes = По прямих x і z — { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }: { $xdir ->
        [e] на схід
       *[w] на захід
    } до x { $x }, потім { $zdir ->
        [s] на південь
       *[n] на північ
    } до z { $z }
world_portal-route-compare = Через Незер у { $k } { $k ->
        [one] раз
        [few] рази
       *[many] разів
    } коротше: Верхнім світом навпростець { $w } { $w ->
        [one] блок
        [few] блоки
       *[many] блоків
    }
world_portal-route-compare-not = { $way ->
        [little] Через Незер ненабагато коротше
       *[not] Через Незер не коротше
    }: Верхнім світом навпростець { $w } { $w ->
        [one] блок
        [few] блоки
       *[many] блоків
    }
world_portal-route-run = Бігом — близько { $fast } { $fastm ->
        [yes] { $fast ->
            [one] хвилини
           *[other] хвилин
        }
       *[no] { $fast ->
            [one] секунди
           *[other] секунд
        }
    } замість { $slow } { $slowm ->
        [yes] { $slow ->
            [one] хвилини
           *[other] хвилин
        }
       *[no] { $slow ->
            [one] секунди
           *[other] секунд
        }
    }
world_portal-route-both = Щоб обидві пари напевно зійшлися, збудуй свої портали в Незері рівно в точках.
world_portal-route-build-both = Збудую обидва
world_portal-route-over = { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    } Верхнім світом
world_portal-route-overlap = Квадрати перетинаються
world_portal-route-ok = Обидві пари сходяться
world_portal-route-bad = Місце { $n }: пара не сходиться

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Постав місце 1: звідки підеш
           *[other] Постав місце 2: куди йдеш
        }
        [point-again] { $n ->
            [1] Перестав місце 1: звідки підеш
           *[other] Перестав місце 2: куди йдеш
        }
        [place] Постав місце порталу
        [place-again] Перестав місце порталу
        [own] { $side ->
            [nether] Постав свій портал у Незері
           *[overworld] Постав свій портал у Верхньому світі
        }
       *[point-own] Постав свій портал місця { $n } у Незері
    }
world_portal-put-how = { $how ->
        [map] Клацни по мапі або по порталу.
        [keys] Стрілки рухають мапу, Enter — у хрестик посередині.
        [square] Клацни всередині квадрата: там гра його знайде.
        [block] Клацни по блоку.
        [aim] Наведи хрестик на блок і клацни або натисни Enter.
       *[catch] Клацни на вигляд, щоб озиратися мишкою. Потім наведи хрестик на блок і клацни. Або одразу Enter — у блок посередині.
    } { $esc ->
        [mouse] Esc — відпустити мишку.
        [again] Esc — лишити як було.
       *[off] Esc — скасувати.
    }
world_portal-put-elsewhere = { $what ->
        [point] Місця дороги ставлять у Верхньому світі.
        [place] { $side ->
            [nether] Це місце — у Незері.
           *[overworld] Це місце — у Верхньому світі.
        }
       *[own] { $side ->
            [nether] Свій портал ставлять у Незері.
           *[overworld] Свій портал ставлять у Верхньому світі.
        }
    }
world_portal-put-here = { $at ->
        [portal] Сюди: портал біля x { $x }, y { $y }, z { $z }
        [gem] Сюди: портал у чанку біля x { $x }, z { $z }
        [solid] Сюди: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Сюди: x { $x }, y { $y }, z { $z }
       *[block] Сюди: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Лишилося як було
       *[no] Нічого не поставлено
    }
world_portal-again = Переставити
world_portal-put-start = Поставити
world_portal-player = Біля гравця
    .tip = Туди, де гравець був під час останнього збереження світу
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = За координатами
world_portal-typed = Координата { $k }
world_portal-own-elsewhere = Поставлю в іншому місці
world_portal-own-at-point = У точку x { $x }, z { $z }
world_portal-place-word = Місце порталу
world_portal-route-state = { $state ->
        [put] ставлю
        [again] переставляю
        [wait] поставиш після місця { $n }
       *[none] не поставлено
    }
world_portal-route-later = Дорога з’явиться, коли буде поставлено обидва місця.
world_portal-route-own = Свій портал у Незері · ставлю
world_portal-route-badge = { $n ->
        [1] Місце 1, звідки підеш. Клацни, щоб переставити.
       *[other] Місце 2, куди йдеш. Клацни, щоб переставити.
    }
world_portal-route-click = Переставити місце — «{ world_portal-again }» у картці або клацання по його знаку на мапі. Картки чанків повернуться, коли натиснеш «{ world_portal-done }».
world_portal-click = Переставити місце чи свій портал — кнопками в картці. Картки чанків повернуться, коли натиснеш «{ world_portal-done }».
