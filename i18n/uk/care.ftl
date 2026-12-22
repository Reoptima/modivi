# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Закріпити цю версію
care-pin-tip = Тоді «Оновити все» не чіпатиме цей файл, і значка оновлення в нього не буде. Оновити його сам можна завжди.
care-pin-on = Закріплено: «Оновити все» цей файл не чіпає.
care-pin-held = Є нова версія { $version }, але файл закріплений, тому сам не оновиться.
care-pin-update = Усе одно оновити
care-pin-update-tip = Закріплення залишиться — уже на новій версії.
care-pin-mark = Закріплений: «Оновити все» його не чіпає
care-pin-mark-held = Закріплений. Є нова версія: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = «{ $a }» і «{ $b }» разом не працюють: обидва змінюють те, як гра малює світ. Гра може не запуститися або вилетіти.
care-known-shaders = «{ $a }» і «{ $b }» разом не працюють: обидва додають шейдери й заважають одне одному. Гра може не запуститися або вилетіти.
care-known-replaced = «{ $b }» уже вміє все, що робив «{ $a }», і разом вони заважають одне одному.
care-known-fix = Вимкнути «{ $name }»

## Abandoned mods
care-stale = «{ $name }» давно не оновлювався: востаннє понад { $years ->
        [1] рік
        [one] { $years } рік
        [few] { $years } роки
       *[other] { $years } років
    } тому, і версії для { $mc } у нього на Modrinth немає. Поки він працює — усе добре.
care-archived = Автори більше не розвивають «{ $name }»: на Modrinth він в архіві. Поки він працює — усе добре.
care-stale-home = { care-stale } Схожі моди є на його сторінці.
care-archived-home = { care-archived } Схожі моди є на його сторінці.
care-similar = Схожі моди
care-similar-wait = Шукаю схожі моди…
care-similar-none = Схожих модів для твоєї гри не знайшлося.
care-similar-error = Не вдалося знайти схожі моди: { $error }
care-similar-tip = Відкрити сторінку цього мода
care-similar-line = { $author } · { $count } { $n ->
        [one] завантаження
        [few] завантаження
       *[many] завантажень
    } · { $about }
