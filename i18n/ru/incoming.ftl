# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a file is dragged onto it (a pack, a resource pack, a shader).
incoming-drop = Отпусти файл — посмотрю, что в нём

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Выбери свои моды
incoming-kind-mods = Моды (.jar)
incoming-title-packs = Выбери ресурспаки
incoming-kind-packs = Ресурспаки (.zip)
incoming-title-shaders = Выбери шейдеры
incoming-kind-shaders = Шейдеры (.zip)
incoming-title-pack = Выбери файл сборки модов
incoming-kind-pack = Сборки модов (.mrpack, .zip)
incoming-title-picture = Выбери картинку сборки модов
incoming-kind-picture = Картинки (.png, .jpg, .webp, .gif)
incoming-title-world = Выбери файл мира
incoming-kind-world = Миры (.mrpack, .zip)

## The question before resource packs or shaders from files are copied in. $n: how many.
incoming-put-packs = Поставить { $n } { $n ->
        [one] ресурспак
        [few] ресурспака
       *[many] ресурспаков
    }?
incoming-put-shaders = Поставить { $n } { $n ->
        [one] шейдер
        [few] шейдера
       *[many] шейдеров
    }?
# Resource packs and shaders together.
incoming-put-files = Поставить { $n } { $n ->
        [one] файл
        [few] файла
       *[many] файлов
    }?
incoming-put = Поставить
# Under the question. $kind: pack, shader or both.
incoming-put-note = В папку игры ляжет копия, а твой файл останется на месте. { $kind ->
        [pack] Ресурспак сразу включится; выключить его можно в списке «{ pages-tab-packs }».
        [shader] Шейдер сразу включится (из нескольких — первый); выключить его можно в списке «{ pages-tab-shaders }».
       *[both] Они сразу включатся (из шейдеров — первый); выключить их можно в списках «{ pages-tab-packs }» и «{ pages-tab-shaders }».
    }
# A data pack dropped or picked: it goes into a world, which Modivi cannot do yet. $file: its file.
incoming-datapack = «{ $file }» — это датапак. Он ставится в мир, а Modivi пока так не умеет.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Такие файлы Modivi не ставит. Он понимает моды (.jar), ресурспаки и шейдеры (.zip), сборки модов (.mrpack) и картинки сборок.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = В буфере обмена нет картинки. Скопируй картинку сборки в чате и нажми ещё раз.
