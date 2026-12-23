net-link-report = Informar de un error
net-link-wiki = Wiki
net-link-donate = Apoyar al autor

net-gb = { $gb } GB
net-gb-tenths = { $whole },{ $tenth } GB

net-installed = Instalado: { $files }
net-dep-failed = {" "}(no se pudo instalar algo que necesita — { $error })
net-from-fabric = { $name } (del sitio de Fabric)
net-already = Ya está instalado
net-installed-unchecked = Instalado: { $name }. El antivirus no respondió, así que no se pudo comprobar este archivo.
net-backed-up = Movido a la copia de seguridad: { $name }
net-updated = Actualizado: { $name }, versión { $version }
net-disabled = Desactivado: { $name }
net-enabled = Activado: { $name }
net-restored = Dejado como estaba: { $n } { $n ->
        [one] archivo
       *[other] archivos
    }
net-wrote = Ajustes guardados: { $file }
net-loader-updated = Se actualizó { $loader } a { $version }
net-launcher-switched = Launcher cambiado a Minecraft { $mc } ({ $loader } { $version })
net-memory-set = Ahora el juego puede usar hasta { $gb } GB de memoria

net-failed = fallo
net-loader-no-profile = { $loader } no envió la descripción de la versión
net-loader-by-hand = { $loader } solo se instala con su propio instalador, desde el sitio de { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = No se pudo poner { $loader } en esta versión: su archivo no está hecho como el del instalador y no está claro qué se puede cambiar en él. No se ha cambiado nada en él. El instalador del sitio de { $loader } puede poner al lado una versión normal.
net-no-launcher-profile = el launcher no tiene un perfil con la versión { $version }
net-no-version = en Modrinth no hay versión para { $loader } { $mc }
net-no-version-plain = en Modrinth no hay versión para el juego { $mc } sin mods
net-no-version-any = en Modrinth no hay versión para el juego { $mc }
net-no-files = esta versión no tiene archivos
net-odd-path = ruta rara
net-suspicious-link = enlace sospechoso: { $url }
net-odd-name = nombre de archivo raro: { $file }
net-danger = el antivirus encontró algo peligroso en “{ $file }”, así que este mod no se instaló
net-github-wait = GitHub pide esperar un minuto: hubo demasiadas búsquedas seguidas

net-read-enough = ya se leyó lo suficiente
net-no-ranges = el servidor no da el archivo por partes
net-before-start = antes del inicio del archivo
net-no-size = tamaño desconocido
net-unreadable = no se pudo leer

net-file-failed = { $name }: { $why }
net-why-offline = se ha ido internet. «Reintentar» seguirá desde donde se cortó.
net-why-broke = la conexión se cortó tres veces. «Reintentar» seguirá desde donde se cortó.
net-why-broke-parts = la conexión se cortó tres veces. «{ queue-parts }» seguirá desde donde se cortó.
net-why-down = { $site } no responde ahora mismo. Inténtalo dentro de un par de minutos.
net-why-closed = { $site } no deja entrar desde esta red.
net-why-gone = este archivo ya no está en { $site }.
net-why-spoilt = el archivo llegó dañado dos veces.
net-why-full = no hay espacio suficiente en el disco.
net-why-denied = no hay permiso para escribir en la carpeta del juego.
net-why-locked = otro programa está usando el archivo; seguramente el juego o el launcher.
net-why-stopped = detenido.
net-say-net = no hay conexión con { $site }. Revisa internet.
net-say-down = { $site } no responde ahora mismo. Inténtalo dentro de un par de minutos.
net-say-closed = { $site } no deja entrar desde esta red.
net-say-busy = { $site } pide esperar un minuto: demasiadas peticiones seguidas.
net-say-old = { $site } ya no responde a esta versión de Modivi. Actualiza Modivi.
net-say-clock = no se puede comprobar que esto sea { $site }: parece que el reloj del ordenador no va bien. Hoy marca { $day }/{ $month }/{ $year }. Revisa la fecha y la hora.
net-say-swapped = algo entre Modivi y { $site } sustituye la conexión: casi siempre un antivirus o la red de la escuela o del trabajo. Prueba con otra red.
net-say-gone = { $site } no tiene esto: quizá lo quitaron.
net-say-odd = { $site } respondió algo que no se entiende. Inténtalo de nuevo un poco más tarde.

net-install-made = El launcher de Minecraft tiene una nueva instalación: «{ $name }»
net-install-there = La instalación «{ $name }» ya está en el launcher de Minecraft
net-install-removed = Instalación «{ $name }» quitada: su carpeta está en las copias de Modivi
net-install-gone = No hay ninguna instalación «{ $name }» en el launcher de Minecraft
net-install-open = Primero cierra el juego de la instalación «{ $name }»
net-install-made-in = { $launcher } tiene una nueva instalación: «{ $name }»
net-install-folder = La carpeta «{ $path }» ya está ocupada: ponle otro nombre a la instalación
net-install-unsafe = Modivi no quitará la carpeta «{ $path }» entera: no es la carpeta de un solo juego. Quita la instalación en el propio launcher de Minecraft y ordena tú la carpeta

net-settings-stale = La configuración de «{ $file }» cambió. La dejé como está. Vuelve a abrir la configuración.

# Old queued settings write without the original fingerprint.
net-settings-legacy = Esta tarea antigua no incluye la versión original. Vuelve a abrir los ajustes y repite el cambio.
