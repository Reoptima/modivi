sharing-title = Compartir modpack
sharing-about = Da tu modpack como archivo, como imagen o por Wi-Fi, o toma el de otra persona.

sharing-give = Dar el mío

sharing-take = Tomar el de otro

sharing-picture = Imagen del modpack

sharing-picture-hint = Lo más fácil: copio una imagen y tú la pegas en el chat. A quien la reciba le basta con copiarla y pulsar “{ sharing-take-paste }” o { $keys } en Modivi. En la imagen solo entra lo que está en Modrinth.

sharing-picture-make = Hacer la imagen

sharing-wifi = Por Wi-Fi, a un ordenador cercano

sharing-wifi-hint = Si los dos ordenadores están en la misma red Wi-Fi. Se pasa todo, incluso los mods que no son de Modrinth. En el otro ordenador se abre “Tomar el de otro” y “Por Wi-Fi”.

sharing-wifi-start = Compartir por Wi-Fi

sharing-file = Archivo del modpack

sharing-file-hint = A quien reciba este archivo le basta con elegirlo en Modivi, en “{ sharing-take }”, o arrastrarlo a la ventana, y tendrá los mismos mods, paquetes de recursos y shaders. El archivo también se abre en Prism y en Modrinth App.

sharing-save = Guardar todo en “Descargas”

sharing-pick = Elegir qué incluir…
    .tip = Quita lo que no quieras compartir, o toma solo lo que necesites

sharing-list = Lista en texto

sharing-list-hint = Nombres y enlaces, para mandarlos por el chat.

sharing-copy = Copiar la lista

sharing-copied = Lista copiada: pégala en el chat

sharing-server = Mods para el servidor

sharing-server-hint = Pondré en otra carpeta solo lo que necesita el servidor (sin minimapas, shaders ni otras cosas “para los ojos”) y escribiré qué Fabric instalar allí.

sharing-server-make = Preparar mods para el servidor
sharing-server-own = ¿El servidor está en este ordenador? Abre “{ own_server-title }”
    .tip = Ahí el propio Modivi compara los mods del servidor con los tuyos y los arregla

sharing-server-done = Mods para el servidor preparados: { $folder }

sharing-server-failed = No se pudo preparar el paquete de mods del servidor: { $error }

sharing-take-wifi = Por Wi-Fi

sharing-take-wifi-hint = Si el ordenador con el modpack está cerca, en la misma red Wi-Fi, y ya se pulsó allí “Compartir por Wi-Fi”.

sharing-take-wifi-find = Buscar modpacks cerca

sharing-take-picture = Con una imagen

sharing-take-picture-hint = Copia la imagen del modpack desde el chat y pulsa “{ sharing-take-paste }” (o { $keys }). Si la imagen está en un archivo, elígela con el botón o arrástrala a esta ventana.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Pegar imagen
    .tip = Tomaré la imagen que copiaste, como con { $keys }, y te mostraré qué hay en este modpack.
sharing-take-picture-choose = Elegir imagen…

sharing-take-file = Con un archivo

sharing-take-file-hint = Elige el archivo del modpack (.mrpack) con el botón o arrástralo a esta ventana. Primero te mostraré qué cambiará y solo después te preguntaré.
sharing-take-file-choose = Elegir archivo del modpack…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Se abrirá una ventana para elegir un archivo, directamente en “Descargas”. También puedes elegir en cualquier otra carpeta.

sharing-pack-saving = Guardando el modpack…

sharing-pack-saved = Modpack guardado: { $file }

sharing-pack-failed = No se pudo guardar el modpack: { $error }

sharing-picture-name = Modpack para Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }

sharing-picture-packs = { $n ->
        [one] { $n } paquete de recursos
       *[other] { $n } paquetes de recursos
    }

sharing-picture-shaders = { $n ->
        [one] { $n } shader
       *[other] { $n } shaders
    }

sharing-picture-how = Copia esta imagen y pulsa “{ sharing-take-paste }” o { $keys } en Modivi, y tendrás el mismo modpack.

sharing-picture-left = { $n ->
        [1] No cabe en la imagen porque no está en Modrinth: { $names }. Un archivo así solo se puede pasar en un archivo de modpack.
       *[other] No caben en la imagen porque no están en Modrinth ({ $n }): { $names }. Archivos así solo se pueden pasar en un archivo de modpack.
    }

sharing-picture-copy = Copiar la imagen

sharing-picture-save = Guardar en “Descargas”

sharing-picture-copied = Imagen copiada: pégala en el chat ({ $keys })

sharing-picture-saved = Imagen guardada: { $file }

sharing-picture-save-failed = No se pudo guardar la imagen: { $error }

sharing-picture-too-big = No se pudo hacer la imagen: tantos archivos no caben en una sola. Mejor guarda un archivo de modpack.

sharing-picture-empty = No se pudo hacer la imagen: ninguno de los archivos elegidos está en Modrinth.

sharing-give-title = Compartiendo por Wi-Fi

sharing-give-code = Código del modpack

sharing-give-how = En el otro ordenador abre Modivi y luego “{ main-nav-more }”, “{ sharing-title }”, la pestaña “{ sharing-take }” y “{ sharing-take-wifi }”. Ahí estará este modpack con el código { $code }.

sharing-give-waiting = Esperando a que tomen el modpack…

sharing-give-served = Archivos dados: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows puede preguntar si Modivi puede usar la red. Pulsa “{ $allow }”; si no, los otros ordenadores no te verán.
    [macos] macOS puede preguntar si Modivi puede aceptar conexiones entrantes. Permítelo; si no, los otros ordenadores no te verán.
   *[other] Si el ordenador tiene un cortafuegos activado, permite en él las conexiones entrantes de Modivi; si no, los otros ordenadores no te verán.
}
sharing-allow-access = Permitir acceso
sharing-cancel = Cancelar

sharing-give-trouble = ¿Los otros ordenadores no te ven?

sharing-give-trouble-text = { $os ->
    [windows] Comprueba que los dos estén en la misma red Wi-Fi y que no sea una red de invitados. Si Windows preguntó por la red y se pulsó “{ $cancel }”, permite a Modivi usar la red en la configuración de Windows: busca Modivi en la lista y marca las dos casillas. Para eso hacen falta permisos de administrador en este ordenador.
    [macos] Comprueba que los dos estén en la misma red Wi-Fi y que no sea una red de invitados. Si macOS preguntó por la red y se rechazaron las conexiones, permíteselas a Modivi en la configuración del cortafuegos de macOS. Para eso hacen falta permisos de administrador en este ordenador.
   *[other] Comprueba que los dos estén en la misma red Wi-Fi y que no sea una red de invitados. Si el ordenador tiene un cortafuegos activado (por ejemplo, ufw o firewalld), permite en él las conexiones entrantes de Modivi.
}

sharing-give-settings = Abrir la configuración de Windows

sharing-give-stopped = Se dejó de compartir por Wi-Fi: nadie tomó el modpack en 15 minutos.

sharing-give-failed = No se pudo empezar a compartir por Wi-Fi: { $error }

sharing-give-resume-title = Estabas compartiendo un modpack por Wi-Fi

sharing-give-resume = Modivi se cerró mientras compartías un modpack. ¿Compartirlo otra vez para que se pueda tomar entero?

sharing-give-resume-ok = Compartir otra vez

sharing-give-resume-no = No hace falta

sharing-take-title = Modpacks cerca

sharing-take-looking = Buscando modpacks en tu red Wi-Fi…

sharing-take-none = Todavía nadie. Comprueba:

sharing-take-none-shared = que en el otro ordenador se pulsó “Compartir por Wi-Fi” y se ve un código;

sharing-take-none-network = que los dos estén en la misma red Wi-Fi y que no sea de invitados;

sharing-take-none-allowed = que, si allí se preguntó si Modivi puede usar la red, se permitió.

sharing-take-found = Compara el código con la pantalla del otro ordenador y pulsa “Tomar”.

sharing-take-other-game = Este modpack es para Minecraft { $theirs }, y tú tienes { $mine }.

sharing-take-get = Tomar

sharing-take-failed = No se pudo tomar el modpack: { $why }

sharing-take-unreachable = el otro ordenador no responde. ¿Quizás la ventana de compartir ya está cerrada allí? Inténtalo otra vez.

sharing-take-cut = se cortó la conexión. Inténtalo otra vez.

sharing-take-too-big = el modpack es demasiado grande.

sharing-take-listing = Recibiendo la lista…

sharing-take-unfinished = Sin terminar: un modpack por Wi-Fi, archivos recibidos: { $done } de { $total }.

sharing-take-wrong = el archivo “{ $file }” no llegó como decía la lista.

sharing-get-from-friend = Los archivos llegarán directamente desde el otro ordenador; para eso no hace falta internet.

sharing-get-title = Tomando un modpack por Wi-Fi

sharing-get-step-list = Lista

sharing-get-step-files = Archivos

sharing-get-step-put = Instalación

sharing-get-step-check = Comprobación
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: hecho
sharing-get-step-now = { $step }: ahora

sharing-get-files = Archivos recibidos: { $done } de { $total } ({ $size } de { $all })

sharing-get-now = Ahora: { $file }

sharing-get-waiting = Ahora no se ve el otro ordenador. Espero a que allí vuelva a abrirse el compartir por Wi-Fi; todo lo recibido se guarda.

sharing-get-later = Puedes cerrar la ventana e incluso Modivi: la próxima vez seguiré desde el mismo punto.

sharing-get-paused = Sin terminar: archivos recibidos: { $done } de { $total }. ¿Seguir? En el otro ordenador hay que volver a abrir el compartir por Wi-Fi.

sharing-get-putting = Poniendo los archivos en su sitio…

sharing-get-done = ¡Listo! Todos los archivos están en su sitio: { $n }.

sharing-get-missing = Archivos que no están en su sitio: { $n }: { $names }. Puedes intentarlo otra vez.

sharing-get-continue = Seguir

sharing-get-cancel = Cancelar del todo

sharing-pick-title = Qué incluir en el modpack

sharing-pick-hint = Quita las marcas de lo que no quieras compartir, o pulsa “{ windows-untick-all }” y marca solo lo que necesites. Lo que hace falta para que funcionen los mods marcados lo incluiré yo.

sharing-pick-find = Buscar…

sharing-pick-mods = Mods ({ $n })

sharing-pick-libraries = Bibliotecas ({ $n })

sharing-pick-packs = Paquetes de recursos ({ $n })

sharing-pick-shaders = Shaders ({ $n })

sharing-pick-needed = hace falta para “{ $name }”

sharing-pick-strange = no es de Modrinth: llegará sin marca

sharing-pick-strange-picture = no es de Modrinth: no cabe en una imagen

sharing-strangers = No son de Modrinth: { $names }. { $n ->
    [one] Este mod llegará sin marca, y quien lo tome decidirá si lo instala.
   *[other] Estos mods llegarán sin marca, y quien los tome decidirá si los instala.
}

sharing-pick-save = Guardar en “Descargas” ({ $n })

sharing-pick-picture = Hacer la imagen ({ $n })

sharing-pick-wifi = Compartir por Wi-Fi ({ $n })


sharing-import-failed = No se pudo abrir el modpack: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = este archivo no es una imagen o no se puede abrir

sharing-import = ¿Instalar el modpack “{ $name }”?
    .ok = Instalar
    .nothing = No hay nada que instalar: ya tienes todo lo de este modpack.
    .pick = Marca qué quieres tomar. Tus mods que no están en el modpack se quedan donde están.

sharing-world-card-hint = Un solo archivo: tu mundo y los mods con los que se jugó en él.

sharing-world-card-button = Elegir mundo

sharing-world-take = Un mundo con mods

sharing-world-take-hint = Elige el archivo del mundo (.mrpack o .zip) con el botón o arrástralo a esta ventana. El mundo aparecerá en “Un jugador” junto a los tuyos, y tus mundos se quedan como están.
sharing-world-take-choose = Elegir archivo del mundo…

sharing-world-import = ¿Instalar el mundo “{ $world }” con sus mods?
    .alone = ¿Instalar el mundo “{ $world }”?

sharing-way-why-game = El modpack es para “{ $theirs }” y tú tienes “{ $mine }”: por eso, como instalación aparte. Tu juego y sus mundos no cambian.
sharing-way-why-mods = “{ $game }” ya tiene sus propios mods, y el modpack se hizo sin ellos: por eso, como instalación aparte.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Dónde crear la carpeta de la nueva instalación

sharing-get-blocked = Archivos bloqueados por el antivirus: { $n }. No volveré a descargarlos.

sharing-changed-pack = Si el modpack cambió, cancela la transferencia y vuelve a elegirlo.
