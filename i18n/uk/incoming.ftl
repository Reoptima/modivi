# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Відпусти файл — подивлюся, що в ньому

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Вибери свої моди
incoming-kind-mods = Моди (.jar)
incoming-title-packs = Вибери пакети ресурсів
incoming-kind-packs = Пакети ресурсів (.zip)
incoming-title-shaders = Вибери шейдери
incoming-kind-shaders = Шейдери (.zip)
incoming-title-pack = Вибери файл збірки модів
incoming-kind-pack = Збірки модів (.mrpack, .zip)
incoming-title-picture = Вибери картинку збірки модів
incoming-kind-picture = Картинки (.png, .jpg, .webp, .gif)
incoming-title-world = Вибери файл світу
incoming-kind-world = Світи (.mrpack, .zip)

incoming-put-packs = Поставити { $n } { $n ->
        [one] пакет ресурсів
        [few] пакети ресурсів
       *[many] пакетів ресурсів
    }?
incoming-put-shaders = Поставити { $n } { $n ->
        [one] шейдер
        [few] шейдери
       *[many] шейдерів
    }?
incoming-put-files = Поставити { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }?
incoming-put = Поставити
incoming-put-note = У теку гри ляже копія, а твій файл залишиться на місці. { $kind ->
        [pack] Пакет ресурсів одразу ввімкнеться; вимкнути його можна у списку «{ pages-tab-packs }».
        [shader] Шейдер одразу ввімкнеться (з кількох — перший); вимкнути його можна у списку «{ pages-tab-shaders }».
       *[both] Вони одразу ввімкнуться (з шейдерів — перший); вимкнути їх можна у списках «{ pages-tab-packs }» і «{ pages-tab-shaders }».
    }
incoming-datapack = «{ $file }» — це пакет даних. Він ставиться у світ, а Modivi поки так не вміє.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Такі файли Modivi не ставить. Він розуміє моди (.jar), пакети ресурсів і шейдери (.zip), збірки модів (.mrpack) і картинки збірок.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = У буфері обміну немає картинки. Скопіюй картинку збірки в чаті й натисни ще раз.
