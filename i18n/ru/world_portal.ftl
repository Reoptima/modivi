# Texts of src/world/portal_view.rs and src/world/view3d/plan_view.rs: the Nether portals, their pairs and «Где строить
# портал», the planner of a portal that leads both ways. Game items are named as in the game (26.3) of this language.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Порталы
    .tip = Порталы в Незер и обратно. Число справа — сколько их. Щёлкни по порталу на карте — покажу, куда он ведёт.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Портал в Незер
        [overworld] Портал в обычный мир
       *[other] Портал Незера
    }
world_portal-looking = Смотрю, куда ведёт портал…
# The chunk was read with a portal, but there is none now.
world_portal-gone = Портала здесь уже нет: его сломали после того, как Modivi прочитал карту.
# One of several portals of a chunk. $x, $y, $z: its corner block.
world_portal-one = Портал у x { $x }, y { $y }, z { $z }
# A portal the game does not find: no record of it in the world's files.
world_portal-unseen = Игра этот портал не видит: в записях мира его нет. Так бывает после правки мира программами. Потуши его и зажги снова — тогда увидит.
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Пара в Незере — около x { $x }, z { $z }
       *[overworld] Пара в обычном мире — около x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Там уже есть портал: x { $x }, z { $z } — игра приведёт к нему
world_portal-none = Рядом портала нет: игра построит новый
world_portal-either = Там два одинаково близких портала: игра возьмёт любой из них
# A wide portal: where it leads depends on where one stands in it. The lines of `world_portal-way` follow.
world_portal-depends = Зависит от того, где встанешь в портале:
# $end: west, east, north, south (the portal's ends), some (a part of it). $what: place (the planner's place), own (the
# portal one will build), portal, either (one of two as near), new (the game builds one). $x, $y, $z: that portal's
# corner block, or where the game builds.
world_portal-way = { $end ->
        [west] у западного края —
        [east] у восточного края —
        [north] у северного края —
        [south] у южного края —
       *[some] в одной из частей —
    } { $what ->
        [place] к порталу на месте
        [own] к твоему новому порталу
        [portal] к порталу у x { $x }, y { $y }, z { $z }
        [either] к одному из двух одинаково близких порталов у x { $x }, y { $y }, z { $z }
       *[new] игра построит новый у x { $x }, z { $z }
    }
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] В Незере ещё никто не был. Когда войдёшь в этот портал, игра построит пару около x { $x }, z { $z }
       *[overworld] В обычном мире ещё никто не был. Когда войдёшь в этот портал, игра построит пару около x { $x }, z { $z }
    }
world_portal-show = Показать
    .tip = { $to ->
        [nether] Открыть Незер на этом месте
       *[overworld] Открыть обычный мир на этом месте
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] В Незере это место — около x { $x }, z { $z }
       *[overworld] В обычном мире это место — около x { $x }, z { $z }
    }

## The pair shown on the map («Показать») and the planner's drawings, on the map and in 3D
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Сюда ведёт портал из обычного мира
       *[nether] Сюда ведёт портал из Незера
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Здесь игра ищет портал: на { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    } в каждую сторону
world_portal-taken = Игра приведёт сюда
# Over a portal ticked «Уберу».
world_portal-mine = Уберу
# Over the place: the portal it is, or the frame to build (then «-mine-new»).
world_portal-mine-place = Твой портал
world_portal-mine-new = Твой новый портал

## «Где строить портал»: its button and head
world_portal-plan = Где строить портал
    .tip = Покажу, где построить портал, чтобы он вёл туда и обратно — в одну пару
world_portal-plan-off = Порталы в Незер ведут только между обычным миром и Незером: Энд и измерения модов Modivi не считает
world_portal-done = Готово
    .tip = Закрыть «{ world_portal-plan }» (Esc)

## The place
# $side: nether, overworld: where the place is.
world_portal-at = { $side ->
        [nether] Портал в Незере
       *[overworld] Портал в обычном мире
    }
# The name of a coordinate field, for a screen reader. $of: place, own (the portal one will build). $k: x, y, z.
world_portal-field = { $of ->
        [own] Твой новый портал, { $k }
       *[place] Место, { $k }
    }
world_portal-field-y = Высота ног в портале — нижний ряд проёма, как Y на экране F3
world_portal-copy = Скопировать
world_portal-copied = Скопировано
# For a screen reader: «Скопировать» (or «Скопировано», $button) and the coordinates it copies; the card has two.
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Или выбери портал
# $x, $z: a portal of this dimension; $n: how far from the place.
world_portal-pick-row = x { $x }, z { $z } — { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }
# A portal standing chosen. $w, $h: its opening, wide and high; $axis: x or z.
world_portal-ready = Готовый портал { $w } × { $h }, вдоль { $axis }
# Straight, without height. $side: where the place is (nether, overworld). $from: player, spawn (the world's spawn).
# $walk: blocks in the Overworld; $nether: blocks in the Nether.
world_portal-road = { $side ->
        [nether] { $from ->
            [player] От игрока — { $nether } { $nether ->
                [one] блок
                [few] блока
               *[many] блоков
            } по Незеру; в обычном мире это { $walk }
           *[spawn] От точки появления — { $nether } { $nether ->
                [one] блок
                [few] блока
               *[many] блоков
            } по Незеру; в обычном мире это { $walk }
        }
       *[overworld] { $from ->
            [player] От игрока — { $walk } { $walk ->
                [one] блок
                [few] блока
               *[many] блоков
            } пешком или около { $nether } через Незер
           *[spawn] От точки появления — { $walk } { $walk ->
                [one] блок
                [few] блока
               *[many] блоков
            } пешком или около { $nether } через Незер
        }
    }

## The other side
# $side: nether, overworld.
world_portal-there-side = { $side ->
        [nether] В Незере
       *[overworld] В обычном мире
    }
world_portal-build = Строй портал здесь: x { $x }, y { $y }, z { $z }
# $n: the square's side in blocks (33 in the Nether, 257 in the Overworld).
world_portal-square = [Где игра ищет](term-portal-search): квадрат { $n } × { $n } вокруг этой точки, на любой высоте
world_portal-empty = Порталов здесь нет — игра построит новый рядом с точкой
# A portal in a square where the game looks. $n: blocks to the point ($to: point) or to the place ($to: place).
# $taken: yes when the game will take it.
world_portal-row = Портал у x { $x }, y { $y }, z { $z } — { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    } { $to ->
        [place] до места
       *[point] до точки
    }{ $taken ->
        [yes] , игра возьмёт его
       *[no] {""}
    }
world_portal-break = Уберу
    .tip = Посчитаю так, будто этого портала нет, и напишу, как его убрать
world_portal-own = Построю свой здесь
    .tip = Добавлю в план новый портал 2 × 3 в рамке 4 × 5 у этой точки. Его место можно поправить полями или кнопкой «{ world_portal-own-elsewhere }».
# $axis: x, z.
world_portal-along = Вдоль { $axis }
world_portal-floor-fair = Там ещё никто не был — какой там пол, Modivi не показывает в честной игре
world_portal-floor-here = Стоит на полу: Y { $y }
# $n: blocks from the portal's height; $way: higher, lower.
world_portal-floor = Пол рядом: Y { $y } — на { $n } { $way ->
        [higher] выше
       *[lower] ниже
    } точки
world_portal-floor-set = Поставить на пол
world_portal-floor-none = Рядом с точкой пола нет
world_portal-lava = Под этим местом лава
# $side: nether, overworld.
world_portal-show-there = { $side ->
        [nether] Показать в Незере
       *[overworld] Показать в обычном мире
    }
world_portal-show-place = Показать место
world_portal-failed = Не удалось прочитать мир — попробую ещё раз

## What the game will do
# $what: place, own, portal, either, new (as in `world_portal-way`).
world_portal-to-there = Туда: { $what ->
        [place] к порталу на месте
        [own] к твоему новому порталу
        [portal] к порталу у x { $x }, y { $y }, z { $z }
        [either] к одному из двух одинаково близких порталов у x { $x }, y { $y }, z { $z }
       *[new] игра построит новый у x { $x }, z { $z }
    }
world_portal-to-there-depends = Туда: зависит от того, где встанешь в портале
# Before the way back from each of several portals taken there.
world_portal-back-from = Из портала у x { $x }, y { $y }, z { $z }:
world_portal-back = Обратно: { $what ->
        [place] сюда же — пара сходится
        [own] к твоему новому порталу — это портал [в одну сторону](term-portal-one-way)
        [portal] к порталу у x { $x }, y { $y }, z { $z } — это портал [в одну сторону](term-portal-one-way)
        [either] к одному из двух одинаково близких порталов у x { $x }, y { $y }, z { $z } — это может быть портал [в одну сторону](term-portal-one-way)
       *[new] игра построит новый у x { $x }, z { $z } — это портал [в одну сторону](term-portal-one-way)
    }
world_portal-back-depends = Обратно: зависит от того, где встанешь в портале
# Told to a screen reader when the pair meets.
world_portal-pair-ok = Пара сходится
world_portal-fix-build = Чтобы пара сошлась, построй свой портал ровно в x { $x }, y { $y }, z { $z }
world_portal-fix-break = Чтобы пара сошлась, убери портал { $side ->
        [nether] в Незере
       *[overworld] в обычном мире
    } у x { $x }, y { $y }, z { $z }
world_portal-fix-none = Одним шагом пару не свести: попробуй другое место или убери порталы рядом
world_portal-changes = Ещё изменится:
# A portal that will lead elsewhere. $side: where it is. $will, $was: place, own, portal ($wx, $wz / $ox, $oz),
# new (the game builds one), some (depends on where one stands).
world_portal-change = { $side ->
        [nether] Портал в Незере
       *[overworld] Портал в обычном мире
    } у x { $x }, z { $z } будет вести { $will ->
        [place] к порталу на месте
        [own] к твоему новому порталу
        [portal] к порталу у x { $wx }, z { $wz }
        [new] к новому порталу, который построит игра
       *[some] в разные места — смотря где встанешь
    }, а не { $was ->
        [place] к порталу на месте
        [own] к твоему новому порталу
        [portal] к порталу у x { $ox }, z { $oz }
        [new] к новому порталу, который построила бы игра
       *[some] в разные места
    }

## A portal to be broken: a note for each
# $side: nether, overworld.
world_portal-note = Убрать портал { $side ->
        [nether] в Незере
       *[overworld] в обычном мире
    } у x { $x }, y { $y }, z { $z }
# How to get there. $how: portal (a portal standing leads to it: $px, $pz), here (in the place's dimension, $n from the
# place), near ($n from the point one's portal leads to).
world_portal-note-way = { $how ->
        [portal] Сейчас к нему ведёт портал у x { $px }, z { $pz }
        [here] В { $n } { $n ->
            [one] блоке
           *[other] блоках
        } от места
       *[near] В { $n } { $n ->
            [one] блоке
           *[other] блоках
        } от точки, куда приведёт твой портал
    }
world_portal-note-take = Возьми с собой огниво или огненный заряд и 10 блоков обсидиана. Если сломать портал на той стороне, дороги назад не будет, пока не зажжёшь новый.
world_portal-note-pick = Быстрее всего рамку ломает алмазная или незеритовая кирка — около 9 секунд на блок; железная — около 40 секунд, рука — около 4 минут. Сломай любой блок рамки, кроме угла.
world_portal-note-order = Сначала построй и зажги свой портал, потом ломай этот — тогда дорога назад есть всегда.

## Under the card
world_portal-saved = Всё — как при последнем сохранении мира. Считаются только обычный мир и Незер: Энд и измерения модов Modivi не считает.
world_portal-live = Игра открыта: она сохраняет мир раз в 5 минут, а в одиночной игре — ещё и на паузе (Esc). Портал, который ты только что зажёг или сломал, Modivi увидит после сохранения.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Один портал
world_portal-mode-road = Дорога через Незер
    .tip = Два места обычного мира и дорога между ними через Незер: где строить порталы, сколько идти и куда
# The places of the road by their number ($n: 1, 2): where it starts and where it goes.
world_portal-route-end = { $n ->
        [1] Откуда
       *[other] Куда
    }
# Where a place is. $built: yes (a portal stands there), no (one to build). $x, $y, $z: its lowest block.
world_portal-route-at = { $built ->
        [yes] портал у x { $x }, y { $y }, z { $z }
       *[no] новый портал у x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Подробнее
    .tip = Открыть это место в «{ world_portal-mode-one }»: порталы рядом, «{ world_portal-break }», пол, что взять с собой
# Over «Один портал» showing a place of the road. $n: 1, 2.
world_portal-route-of = Место { $n } дороги через Незер
# A place's pair in a line. $how: ok (it meets: the Nether portal at $x, $y, $z), own (it meets with the portal one will
# build), new (no portal there: the game will build one near the point $x, $y, $z), cross (it leads to the Nether portal of
# place $other), cross-back (back it leads to place $other), back (back it leads to the portal at $x, $y, $z), back-new
# (back the game will build a new portal at $x, $z), either (two portals as near), depends (a wide portal).
world_portal-route-pair = { $how ->
        [ok] Пара сходится: в Незере — у x { $x }, y { $y }, z { $z }
        [own] Пара сходится: в Незере — твой новый портал у x { $x }, y { $y }, z { $z }
        [new] Портала в Незере ещё нет: игра построит новый в 16 блоках от x { $x }, y { $y }, z { $z }. Где именно, заранее не сказать
        [cross] Пара не сходится: в Незере игра приведёт к порталу места { $other } у x { $x }, y { $y }, z { $z }
        [cross-back] Пара не сходится: обратно игра выведет к месту { $other }
        [back] Пара не сходится: обратно игра выведет к порталу у x { $x }, y { $y }, z { $z } — это портал [в одну сторону](term-portal-one-way)
        [back-new] Пара не сходится: обратно игра построит новый портал у x { $x }, z { $z } — это портал [в одну сторону](term-portal-one-way)
        [either] В Незере — один из двух одинаково близких порталов у x { $x }, y { $y }, z { $z }: какой возьмёт игра, заранее не сказать
       *[depends] Куда приведёт портал, зависит от того, где встанешь в нём — смотри «{ world_portal-route-details }»
    }
# A place's own portal the game will not take. $far: yes (it is farther than 16 blocks from the point $x, $z: the game
# does not find it), no (the portal at $x, $y, $z is nearer to the point).
world_portal-route-passed = { $far ->
        [yes] Твой новый портал игра не найдёт: он дальше 16 блоков от точки x { $x }, z { $z }
       *[no] Твой новый портал игра не возьмёт: портал у x { $x }, y { $y }, z { $z } ближе к точке
    }
world_portal-route-cross = Концы перепутаются: квадраты, где игра ищет порталы мест 1 и 2 в Незере, пересекаются.
# $n: the place whose pair meets only while its Nether portal stands; $other: the other place.
world_portal-route-fragile = Квадраты поиска мест 1 и 2 в Незере пересекаются. Пока стоит портал места { $n } в Незере, пары сходятся. Если его сломать, место { $n } поведёт к порталу места { $other }.
# $way: there (the place's point in the Nether is kept at the world border), back (its way back out of the Nether).
world_portal-route-edge = { $way ->
        [there] Точка места { $n } в Незере упирается в край мира: игра прижмёт её к краю.
       *[back] Обратный путь места { $n } упирается в край мира: игра прижмёт точку к краю, и пара может не сойтись.
    }
world_portal-route-title = Дорога в Незере
# $n: blocks, straight. $dir: n, ne, e, se, s, sw, w, nw.
# The tip: F3's «Facing» line is not translated in the game. $yaw, $back: its first number facing there and back.
world_portal-route-straight = Напрямик — { $n } { $n ->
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
    .tip = Повернись так, чтобы на экране F3 в строке Facing первое число было около { $yaw }. Обратно — около { $back }.
# $way: up, down, flat. $n: blocks up or down. $a, $b: the heights of the two Nether portals.
world_portal-route-height = { $way ->
        [up] Вверх на { $n }
        [down] Вниз на { $n }
       *[flat] Ровно
    }: порталы в Незере на высоте { $a } и { $b }
world_portal-route-height-unknown = Высоту дороги узнаем, когда порталы в Незере появятся
# Along x first, then z. $n: blocks; $xdir: e, w; $x: where to turn; $zdir: s, n; $z: where to stop.
world_portal-route-axes = По прямым x и z — { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    }: { $xdir ->
        [e] на восток
       *[w] на запад
    } до x { $x }, потом { $zdir ->
        [s] на юг
       *[n] на север
    } до z { $z }
# $k: how many times shorter. $w: blocks, straight in the Overworld.
world_portal-route-compare = Через Незер в { $k } { $k ->
        [one] раз
        [few] раза
       *[many] раз
    } короче: по обычному миру напрямик { $w } { $w ->
        [one] блок
        [few] блока
       *[many] блоков
    }
# Through the Nether less than twice as short: not said in times. $way: little (a little shorter), not (not shorter
# at all). $w: as above.
world_portal-route-compare-not = { $way ->
        [little] Через Незер ненамного короче
       *[not] Через Незер не короче
    }: по обычному миру напрямик { $w } { $w ->
        [one] блок
        [few] блока
       *[many] блоков
    }
# Running, straight: $fast through the Nether, $slow in the Overworld; $fastm, $slowm: yes in minutes, no in seconds.
world_portal-route-run = Бегом — около { $fast } { $fastm ->
        [yes] { $fast ->
            [one] минуты
           *[other] минут
        }
       *[no] { $fast ->
            [one] секунды
           *[other] секунд
        }
    } вместо { $slow } { $slowm ->
        [yes] { $slow ->
            [one] минуты
           *[other] минут
        }
       *[no] { $slow ->
            [one] секунды
           *[other] секунд
        }
    }
world_portal-route-both = Чтобы обе пары сошлись наверняка, построй свои порталы в Незере ровно в точках.
world_portal-route-build-both = Построю оба
# On the map: the straight way between the places in the Overworld, to compare. $n: blocks.
world_portal-route-over = { $n } { $n ->
        [one] блок
        [few] блока
       *[many] блоков
    } по обычному миру
# On the map: where the squares of the two places meet.
world_portal-route-overlap = Квадраты пересекаются
# Told to a screen reader as the road changes.
world_portal-route-ok = Обе пары сходятся
world_portal-route-bad = Место { $n }: пара не сходится

## «Поставь …»: what a click puts while the plate is over the map or the 3D view (portal_view.rs, route_view.rs)
# What is put. $what: point (a place of the road: $n 1 or 2), point-again (that place, put before), place (the portal of
# «Один портал»), place-again, own (its own portal on the other side: $side nether, overworld), point-own (place $n's own
# portal in the Nether).
world_portal-put = { $what ->
        [point] { $n ->
            [1] Поставь место 1: откуда пойдёшь
           *[other] Поставь место 2: куда идёшь
        }
        [point-again] { $n ->
            [1] Переставь место 1: откуда пойдёшь
           *[other] Переставь место 2: куда идёшь
        }
        [place] Поставь место портала
        [place-again] Переставь место портала
        [own] { $side ->
            [nether] Поставь свой портал в Незере
           *[overworld] Поставь свой портал в обычном мире
        }
       *[point-own] Поставь свой портал места { $n } в Незере
    }
# How. $how: map (a click on the map), keys (the map has the keyboard: Enter puts it in the middle), square (an own
# portal: inside its square), block (3D, turning round a point), aim (3D, flying, the mouse caught), catch (3D, flying,
# the mouse not caught yet). $esc: mouse (Esc lets the mouse go first), again (Esc keeps what was there), off.
world_portal-put-how = { $how ->
        [map] Щёлкни по карте или по порталу.
        [keys] Стрелки двигают карту, Enter — в крестик посередине.
        [square] Щёлкни внутри квадрата: там игра его найдёт.
        [block] Щёлкни по блоку.
        [aim] Наведи крестик на блок и щёлкни или нажми Enter.
       *[catch] Щёлкни по виду — мышь будет смотреть. Потом наведи крестик на блок и щёлкни. Или сразу Enter — в блок посередине.
    } { $esc ->
        [mouse] Esc — отпустить мышь.
        [again] Esc — оставить как было.
       *[off] Esc — отмена.
    }
# The dimension shown is not the one it is put in. $what: point (the road's places), place, own; $side: nether, overworld.
world_portal-put-elsewhere = { $what ->
        [point] Места дороги ставят в обычном мире.
        [place] { $side ->
            [nether] Это место — в Незере.
           *[overworld] Это место — в обычном мире.
        }
       *[own] { $side ->
            [nether] Свой портал ставят в Незере.
           *[overworld] Свой портал ставят в обычном мире.
        }
    }
# Where a click puts it now. $at: block ($x, $z), gem (a portal's diamond: the portal of the chunk at $x, $z), portal (a
# portal standing: $x, $y, $z), solid (a block in 3D: its $name, $x, $y, $z), spot (a block in 3D, its name not read yet).
world_portal-put-here = { $at ->
        [portal] Сюда: портал у x { $x }, y { $y }, z { $z }
        [gem] Сюда: портал в чанке у x { $x }, z { $z }
        [solid] Сюда: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Сюда: x { $x }, y { $y }, z { $z }
       *[block] Сюда: x { $x }, z { $z }
    }
# Told to a screen reader after Esc. $again: yes (what was there stays), no (nothing was put).
world_portal-put-off = { $again ->
        [yes] Осталось как было
       *[no] Ничего не поставлено
    }
world_portal-again = Переставить
world_portal-put-start = Поставить
world_portal-player = У игрока
    .tip = Туда, где игрок был при последнем сохранении мира
# A player whose name is not known: where they were.
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = По координатам
# For a screen reader: a field of «По координатам». $k: x, z.
world_portal-typed = Координата { $k }
world_portal-own-elsewhere = Поставлю в другом месте
# Its own portal right at the point. $x, $z.
world_portal-own-at-point = В точку x { $x }, z { $z }
world_portal-place-word = Место портала
# What is being done with a place, after its word. $state: put (being put now), again (being put again), wait (to be put
# after place $n), none (not put).
world_portal-route-state = { $state ->
        [put] ставлю
        [again] переставляю
        [wait] поставишь после места { $n }
       *[none] не поставлено
    }
world_portal-route-later = Дорога появится, когда будут поставлены оба места.
# Over a place's own portal in the Nether being put.
world_portal-route-own = Свой портал в Незере · ставлю
# On the map, over a place's sign while nothing is being put. $n: 1, 2.
world_portal-route-badge = { $n ->
        [1] Место 1, откуда. Щёлкни, чтобы переставить.
       *[other] Место 2, куда. Щёлкни, чтобы переставить.
    }
# Under the map while nothing is being put: the road, «Один портал».
world_portal-route-click = Переставить место — «{ world_portal-again }» в карточке или щелчок по его знаку на карте. Карточки чанков вернутся, когда нажмёшь «{ world_portal-done }».
world_portal-click = Переставить место или свой портал — кнопками в карточке. Карточки чанков вернутся, когда нажмёшь «{ world_portal-done }».
