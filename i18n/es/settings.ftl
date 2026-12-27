# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Ajustes de “{ $name }”
settings-mod-about = Los mismos ajustes que tiene el propio mod. Todo lo guardado se puede deshacer en “{ history-title }”.
settings-server-about = Archivos de ajustes del servidor. Todo lo guardado se puede deshacer en “{ history-title }” de este servidor.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Los archivos de ajustes del servidor y de sus mods. Los rotos van arriba: por su culpa puede que el servidor no se inicie. Todo lo guardado se puede deshacer en “{ history-title }” de este servidor.
settings-shader-title = Shader “{ $name }”
settings-shader-about = Los mismos ajustes que en Iris. Funcionan cuando el juego arranca con este shader.
settings-all-title = Ajustes de los mods
settings-all-about = Los archivos de ajustes de todos los mods, y los shaders. Los rotos van arriba: por ellos el juego puede no arrancar.
settings-search = Buscar un ajuste
settings-loading = Leyendo los ajustes…
settings-save = Guardar
    .tip = Primero muestra qué va a cambiar. El archivo viejo va a la copia de seguridad y se puede recuperar.
settings-undo = Deshacer cambios
    .tip = Volver a dejarlo todo como está ahora en el archivo
settings-undo-ask = ¿Deshacer los cambios?
    .text = Todo volverá a quedar como está ahora en el archivo.
    .stay = Conservarlos
settings-changed = { $n ->
        [one] { $n } ajuste cambiado, sin guardar todavía
       *[other] { $n } ajustes cambiados, sin guardar todavía
    }
settings-changed-some = Hay cambios sin guardar todavía
settings-defaults = Reiniciar
    .tip = Poner todos los ajustes del shader como los pensó su autor

settings-leave = ¿Guardar los cambios?
    .text = Los ajustes cambiaron, pero todavía no se guardaron.
settings-leave-drop = No guardar
settings-leave-stay = Quedarme

settings-check = Revisa qué va a cambiar
    .text = ¿Está todo bien? Si algo se movió sin querer, pulsa “Restaurar” a su lado.
settings-check-warn = Si un valor no sirve, un mod o un shader puede romperse y el juego puede no arrancar. Entonces puedes deshacerlo en “{ history-title }”.
settings-check-wait = Espera un par de segundos y mira la lista: quizá algo cambió sin querer
settings-check-back = Volver a los ajustes
    .tip = No guardar nada todavía
settings-check-keep = Restaurar
    .tip = Dejarlo como estaba: { $value }
settings-check-new = Ajuste nuevo: { $value }
settings-check-gone = Quitado del archivo, era: { $value }
settings-check-text-only = Se cambió el texto de “{ $file }”.

settings-none = Este mod no tiene archivos de ajustes que Modivi sepa cambiar.
settings-nothing-found = No se encontró nada.
settings-key-tip = En el archivo: { $key }
settings-tip-range = Puede ir de { $from } a { $to }
settings-tip-default = Por defecto: { $value }
settings-default = Por defecto
    .tip = Volver a lo que el mod tiene pensado: { $value }
settings-on = activado
settings-off = desactivado
settings-more = Mostrar { $n } más
settings-as-text = Como texto
    .tip = Mostrar el archivo entero tal como está escrito y arreglarlo a mano
settings-as-list = Como lista
settings-file-gone = Este archivo todavía no existe: el mod lo vuelve a escribir cuando arranca el juego.
settings-locked = Modivi no cambia este archivo: sus letras están guardadas a la antigua y se estropearían al guardar.
settings-only-lists = Aquí solo hay listas. Se pueden arreglar abriendo el archivo como texto.
settings-not-sure = Modivi no entiende del todo este archivo: solo se puede cambiar como texto, y Modivi no buscará errores en él.
settings-text-ok = Sin errores
settings-text-bad = Error en la línea { $line }: { $why }.

settings-broken-title = Este archivo está roto
settings-broken-text = Error en la línea { $line }: { $why }. Mientras el archivo siga así, el juego puede no arrancar.
settings-back-good = Dejar como estaba
    .tip = Poner la última copia buena de este archivo: Modivi las guarda solo
settings-reset = Reiniciar
    .tip = Mover el archivo a la copia de seguridad: el mod lo vuelve a escribir, como está pensado, al arrancar el juego.
settings-mend = Arreglar a mano

settings-why-empty = el archivo está vacío
settings-why-cut = el archivo se corta antes de tiempo, falta un corchete de cierre
settings-why-quote = no se cerraron las comillas
settings-why-comment = no se cerró un comentario
settings-why-colon = faltan los dos puntos tras el nombre de un ajuste
settings-why-comma = falta una coma entre dos ajustes
settings-why-extra = sobra algo después del final del archivo
settings-why-odd = hay algo que no se entiende

settings-shader-none = Este shader no tiene ajustes propios.
settings-shader-main = Principal
settings-shader-profile = Perfil
    .tip = Conjuntos de ajustes listos del autor del shader: desde los más rápidos hasta los más bonitos
settings-shader-own = Personalizado

# In place of the lists when there is nothing in them.
settings-all-empty = Todavía no hay ajustes. Los mods crean sus archivos de ajustes cuando el juego arranca con ellos.
settings-all-broken = Rotos
settings-all-mods = Mods
settings-all-shaders = Shaders
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Archivos del servidor
settings-all-other = Otros archivos
    .text = No se pudo unir estos archivos a un mod por su nombre.
settings-all-files = { $n ->
        [one] { $n } archivo de ajustes
       *[other] { $n } archivos de ajustes
    }
settings-all-broken-pill = roto

settings-rejected = Este valor no es válido. Conservé el anterior.

## File navigation, sources and external changes
settings-unread = No se pudo leer el archivo. { $why }
settings-shader-new = El archivo se creará al guardar.
settings-invalid = Revisa el valor y su formato.
settings-source-mod = Archivo de idioma del autor
settings-source-file = Comentario del archivo
settings-source-key = Modivi obtuvo el nombre de la clave.
settings-source = Origen del nombre
settings-tip-text = Consejo de Modivi · Abre el archivo como texto para ver tus cambios.
settings-external = El archivo ha cambiado o no está disponible. El borrador sigue en esta ventana.
settings-initial = Al abrir
settings-on-disk = En el archivo
settings-draft = Borrador
settings-compare = Comparar versiones
settings-take-disk = Descartar mis cambios del archivo
settings-keep-mine = Aplicar mis valores
settings-no-merge = No se pueden combinar los valores de forma segura. Copia lo que necesites del borrador antes de descartarlo.
settings-old-copy = La copia válida puede ser anterior a los últimos cambios. Revísala antes de reemplazar el archivo.
settings-files-changed = Archivos modificados · { $n }
settings-files-tip = Elige los archivos en el siguiente paso. Los demás cambios quedarán en el editor.
