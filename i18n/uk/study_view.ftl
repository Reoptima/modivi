study_view-name = Вивчити
    .tip = Лінійка й рамка: скільки блоків між двома місцями, що лежить у рамці, де руда і що росте.
study_view-done = Готово
    .tip = Закрити лінійку й рамку (Esc)
study_view-ruler = Лінійка
study_view-frame = Рамка
study_view-hint = { $mode ->
        [fly] Наведи приціл на блок і клацни або натисни Enter —
       *[orbit] Клацни по блоку або наведи на нього й натисни Enter —
    } { $what ->
        [ruler] { $step ->
            [second] це друга точка лінійки.
           *[first] це перша точка лінійки.
        }
       *[frame] { $step ->
            [second] це другий кут рамки.
           *[first] це перший кут рамки.
        }
    } { $mode ->
        [fly] Esc — відпустити мишу, ще раз Esc — закрити.
       *[orbit] Esc — закрити.
    }

study_view-said-point = Точка: x { $x }, y { $y }, z { $z }
study_view-said-frame = Рамка { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Точка { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Клацни по двох блоках — лінійка покаже, скільки між ними.
study_view-diff = Різниця
study_view-with-ends = Блоків із краями
study_view-along-x = По x (схід — захід)
study_view-along-y = По y (висота)
study_view-along-z = По z (південь — північ)
study_view-straight = Навпростець: { $tenth ->
        [0] { $whole } { $whole ->
            [one] блок
            [few] блоки
           *[many] блоків
        }
       *[other] { $whole },{ $tenth } блока
    }
study_view-copy-points = Координати
    .tip = Скопіювати координати обох точок
study_view-go-second = До другої точки
    .tip = Вигляд у 3D перенесеться до другої точки.
study_view-reset = Скинути
study_view-copied = Скопійовано

study_view-frame-hint = Клацни по двох блоках — це кути рамки. Усередині порахується все, і те, що в товщі.
study_view-frame-second = Тепер клацни по другому куту.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] клітинка
        [few] клітинки
       *[many] клітинок
    }
study_view-sides = Сторони
    .tip = Посунути кожну сторону рамки на точне число блоків
study_view-new = Нова рамка
    .tip = Прибрати цю рамку й поставити іншу
study_view-edge = Далі рамку не поставити: там закінчуються завантажені блоки. Посунь вигляд або вибери більшу ділянку в «{ world_map-3d-looks }».
study_view-reading = Рахую, що всередині…
study_view-west = Захід
study_view-east = Схід
study_view-bottom = Низ
study_view-top = Верх
study_view-north = Північ
study_view-south = Південь
study_view-less = { $side }: на блок менше
study_view-more = { $side }: на блок більше
study_view-handle = { $side }: тягни, щоб посунути сторону рамки

study_view-tab-blocks = Блоки · { $n }
study_view-tab-things = Речі · { $n }
study_view-tab-ore = Руда · { $n }
study_view-tab-farm = Ферма

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] стос
            [few] стоси
           *[many] стосів
        }
       *[other] { $stacks } { $stacks ->
            [one] стос
            [few] стоси
           *[many] стосів
        } і { $rest }
    }
study_view-copy-list = Скопіювати списком
    .tip = Скопіювати список, щоб вставити його в нотатки чи в чат

study_view-total = Усього { $n } { $n ->
        [one] блок
        [few] блоки
       *[many] блоків
    }: { $slots } { $slots ->
        [one] комірка
        [few] комірки
       *[many] комірок
    }{ $fits ->
        [1] , вміститься в інвентар.
       *[0] , це { $boxes } { $boxes ->
            [one] шалкер
            [few] шалкери
           *[many] шалкерів
        }.
    }
study_view-blocks-note = Пораховано, як у грі: двері й ліжко — один предмет на дві клітинки, подвійна плита — дві плити. Повітря, вода й лава не рахуються.

study_view-holders = { $n } { $n ->
        [one] сховище
        [few] сховища
       *[many] сховищ
    } у рамці
study_view-things-note = Разом із тим, що лежить у шалкерах. Клацни по речі — рамка покаже, де вона лежить.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = найбільше на { $at }
study_view-ore-by-height = { $name } за висотою
study_view-ore-deep = З них у глибинному сланці: { $n }
study_view-ore-all = Показати всі руди
study_view-ore-note = У рамці видно тільки руду. Клацни по руді — залишиться тільки вона, а нижче буде видно, на якій висоті її скільки.

study_view-mobs = Тварини й моби
study_view-young = { $n ->
        [one] { $n } маля
        [few] { $n } маляти
       *[many] { $n } малят
    }
study_view-crops = Посадки
study_view-ripe = достиглих: { $n }
study_view-farm-note = Достиглі — ті, що вже можна зібрати.

study_view-saved = Усе — як під час останнього збереження світу.
