# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Suelta el archivo y miraré qué hay dentro

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Elige tus mods
incoming-kind-mods = Mods (.jar)
incoming-title-packs = Elige paquetes de recursos
incoming-kind-packs = Paquetes de recursos (.zip)
incoming-title-shaders = Elige shaders
incoming-kind-shaders = Shaders (.zip)
incoming-title-pack = Elige un archivo de modpack
incoming-kind-pack = Modpacks (.mrpack, .zip)
incoming-title-picture = Elige una imagen de modpack
incoming-kind-picture = Imágenes (.png, .jpg, .webp, .gif)
incoming-title-world = Elige un archivo de mundo
incoming-kind-world = Mundos (.mrpack, .zip)

incoming-put-packs = ¿Instalar { $n } { $n ->
        [one] paquete de recursos
       *[other] paquetes de recursos
    }?
incoming-put-shaders = ¿Instalar { $n } { $n ->
        [one] shader
       *[other] shaders
    }?
incoming-put-files = ¿Instalar { $n } { $n ->
        [one] archivo
       *[other] archivos
    }?
incoming-put = Instalar
incoming-put-note = Una copia va a la carpeta del juego, y tu archivo se queda donde está. { $kind ->
        [pack] El paquete de recursos se activa enseguida; puedes desactivarlo en la lista “{ pages-tab-packs }”.
        [shader] El shader se activa enseguida (de varios, el primero); puedes desactivarlo en la lista “{ pages-tab-shaders }”.
       *[both] Se activan enseguida (de los shaders, el primero); puedes desactivarlos en las listas “{ pages-tab-packs }” y “{ pages-tab-shaders }”.
    }
incoming-datapack = “{ $file }” es un paquete de datos. Va dentro de un mundo, y Modivi todavía no sabe hacerlo.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Modivi no instala archivos así. Entiende mods (.jar), paquetes de recursos y shaders (.zip), modpacks (.mrpack) e imágenes de modpacks.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = No hay ninguna imagen en el portapapeles. Copia la imagen del modpack en el chat y vuelve a pulsar.
