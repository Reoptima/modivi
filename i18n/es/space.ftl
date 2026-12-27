# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

space-title = Espacio en disco
space-tile = Cuánto ocupan tus mundos, mods y cachés, y qué se puede liberar.
space-about = Qué ocupa espacio en la carpeta del juego y qué se puede quitar sin perder nada.
space-counted = Contado { $when }
space-counting = Contando…
space-again = Contar otra vez
    .tip = Volver a leer todas las carpetas, no solo las que cambiaron
space-first = Estoy contando cuánto ocupa cada cosa. No hace falta esperar: va en segundo plano.
space-folder = Carpeta del juego — { $size }
space-everything = Con los juegos de otros launchers — { $size }
space-reveal = Mostrar en la carpeta

space-group-worlds = Mundos
space-group-caches = Cachés y datos de mods
space-group-build = Mods, paquetes de recursos y ajustes
space-group-game = Archivos del juego y del launcher
space-group-yours = Capturas, mapas y grabaciones
space-group-logs = Registros e informes de crasheos
space-group-modivi = Datos de Modivi
space-group-other = Otros

space-label-needed = hace falta para el juego
    .tip = Sin esto, el juego o los mods no arrancan.
space-label-regen = se vuelve a crear solo
    .tip = El mod o el programa lo vuelve a crear cuando hace falta. Lo dice el propio mod.
space-label-leftover = restos de un mod quitado
    .tip = El mod que lo necesita ya no está en este juego.
space-label-old = viejo
    .tip = Archivos antiguos que ya no se usan.
space-label-yours = tuyo
    .tip = Mundos, capturas y mapas. No vuelven a aparecer solos, por eso no están en “{ space-free-title }”.

space-what-world =
    .tip = El mundo sin las cachés de mods: terreno, jugadores, objetos. Pulsa “Detalles” para ver qué hay dentro.
space-what-mods = Mods
    .tip = La carpeta mods: los mods de este juego.
space-what-packs = Paquetes de recursos
    .tip = La carpeta resourcepacks.
space-what-shaders = Shaders
    .tip = La carpeta shaderpacks.
space-what-config = Ajustes de mods
    .tip = La carpeta config: los ajustes de los mods.
space-what-versions = Versiones del juego
    .tip = El propio juego, de cada versión que instaló el launcher.
space-what-libraries = Bibliotecas
    .tip = Partes del juego y del cargador de mods que descarga el launcher.
space-what-assets = Sonidos e idiomas del juego
    .tip = La carpeta assets: sonidos, música e idiomas de todas las versiones del juego. Los descarga el launcher.
space-what-runtime = Java para el juego
    .tip = El Java que descargó el launcher para abrir el juego.
space-what-launcher = Archivos del launcher
    .tip = Registros, ajustes y archivos temporales del propio launcher de Minecraft (bin, webcache2). No se sabe cuáles se vuelven a crear solos.
space-what-screenshots = Capturas de pantalla
    .tip = Las imágenes que hiciste en el juego (F2).
space-what-xaero-map = Mapa de Xaero's World Map
    .tip = El mapa de los sitios donde estuviste, en mundos y servidores. No es una caché: no vuelve a aparecer solo.
space-what-xaero-points = Puntos de referencia de Xaero's Minimap
    .tip = Puntos de referencia en el minimapa: casa, mina, portales.
space-what-journeymap = Mapa de JourneyMap
    .tip = El mapa de los sitios donde estuviste, con sus puntos de referencia. No vuelve a aparecer solo.
space-what-logs = Registros del juego
    .tip = Lo que el juego escribió sobre sí mismo en el último arranque.
space-what-old-logs = Registros viejos del juego
    .tip = Registros comprimidos de arranques anteriores (archivos .log.gz).
    .after = Se van los registros de arranques anteriores. El juego escribe los nuevos solo.
space-what-crashes = Informes de crasheos
    .tip = Los 10 últimos informes: muestran por qué se cerró el juego.
space-what-old-crashes = Informes de crasheos viejos
    .tip = Todos los informes de crasheos menos los 10 últimos.
    .after = Se quedan los 10 últimos informes.
space-what-backups = Copias para “{ history-title }”
    .tip = Aquí Modivi guarda los archivos sustituidos y quitados, para poder deshacer cualquier cambio.
space-what-old-backups = Copias de más de un mes
    .tip = Copias de archivos de cambios hechos hace más de un mes.
    .after = Esos cambios ya no se podrán deshacer en “{ history-title }”.
space-what-icons = Iconos de mods
    .tip = Una reserva de imágenes para la lista de mods.
    .after = Los iconos se descargan otra vez cuando hacen falta.
space-what-modivi = El resto de Modivi
    .tip = Lo que Modivi recuerda de los mods y los mundos para revisar más rápido.
space-what-voxy = Voxy: terreno lejano
    .tip = Voxy guarda aquí el terreno lejano de este mundo, para dibujarlo mucho más allá de la distancia normal.
    .after = Voxy lo vuelve a crear solo: a tu alrededor mientras juegas, y todo el mundo de una vez con el comando /voxy import current en ese mundo.
space-what-voxy-servers = Voxy: terreno lejano de servidores
    .tip = Voxy guarda aquí el terreno lejano de los servidores donde jugaste.
    .after = Se va el terreno lejano de los servidores. Vuelve cuando juegues allí otra vez.
space-what-vss = { $name }: reserva de terreno
    .tip = El mod prepara aquí terreno lejano por adelantado, para mostrarlo más rápido. El propio mod dice que son datos derivados y que borrarlos siempre es seguro.
    .after = El mod vuelve a crear la reserva cuando hace falta.
space-what-vss-client = { $name }: datos del mod
    .tip = Lo que el mod descargó de los servidores, y sus archivos de trabajo.
space-what-dh = Distant Horizons: terreno lejano
    .tip = Distant Horizons guarda aquí el terreno lejano de este mundo.
    .after = Si Distant Horizons está en el juego, lo vuelve a crear solo.
space-what-dh-servers = Distant Horizons: terreno lejano de servidores
    .tip = Distant Horizons guarda aquí el terreno lejano de los servidores donde jugaste.
    .after = Se va el terreno lejano de los servidores. Vuelve allí donde vayas otra vez.
space-what-bobby = Bobby: terreno de servidores
    .tip = Bobby recuerda el terreno que envió un servidor, para ver más lejos de lo que el servidor permite.
    .after = Se va el terreno recordado. Bobby lo recuerda otra vez cuando juegues allí.
space-what-fabric = Fabric: copias de mods anidados
    .tip = En cada arranque Fabric pone aquí los mods que van dentro de otros mods. Las copias viejas se quedan.
    .after = Fabric vuelve a poner las copias necesarias en el próximo arranque del juego.
space-what-mixin = Mixin: copias para depurar
    .tip = Copias del código cambiado del juego, para buscar fallos. Mixin las borra él mismo en cada arranque.
    .after = No se pierde nada: son solo copias para depurar.
space-what-recordings = { $name }: grabaciones
    .tip = Grabaciones del juego o de voces que hiciste tú. No vuelven a aparecer solas, por eso Modivi nunca propone borrarlas.
space-what-replay-cache = ReplayMod: archivos para ver
    .tip = ReplayMod prepara aquí las grabaciones para verlas y las quita solo después de una semana.
    .after = ReplayMod las prepara de nuevo cuando abras una grabación.
space-what-world-backups = Copias de mundos
    .tip = Copias de mundos hechas por el juego o por un mod de copias. Si le pasa algo a un mundo, se puede recuperar desde una copia. Las que sobran se pueden borrar.
space-what-web-map = { $name }: mapa para el navegador
    .tip = Imágenes del mapa del mundo que el mod dibuja para verlo en un navegador. El mod las dibuja de nuevo solo, pero puede tardar horas, por eso Modivi no propone borrarlas.
space-what-voxelmap = Mapa de VoxelMap
    .tip = El mapa de los sitios donde estuviste en servidores. No vuelve a aparecer solo.
space-what-schematics = Planos de construcciones
    .tip = Planos de construcciones de Litematica y Create. Son tuyos: no vuelven a aparecer solos.
space-what-farsight = Farsight: terreno de servidores
    .tip = Farsight recuerda el terreno que envió un servidor, para ver más lejos.
    .after = Se pierde el terreno recordado. Farsight lo recordará de nuevo cuando juegues allí.
space-what-essential =
    .tip = Archivos del mod Essential: sobre todo lo que descargó, pero también está su inicio de sesión en cuentas. Modivi no los toca.
space-what-block-log = Registro de bloques cambiados
    .tip = Ledger anota quién puso o rompió cada bloque, para poder deshacerlo. El registro no vuelve a aparecer solo.
space-what-other =
    .tip = Modivi no conoce esta carpeta. Se ve cuánto ocupa; lo que hay dentro, mejor míralo tú.
space-what-loose = Archivos en la carpeta del juego
    .tip = Las opciones del juego (options.txt), la lista de servidores y otros archivos sueltos en la carpeta del juego.
space-what-terrain = Terreno: { $dim }
    .tip = Bloques, criaturas y construcciones. Esto es el mundo en sí.
space-what-players = Jugadores
    .tip = Objetos, progresos y estadísticas de los jugadores de este mundo.
space-what-world-data = Datos del mundo
    .tip = Mapas, invasiones, datos de mods y otras cosas que el mundo guarda sobre sí.
space-what-datapacks = Paquetes de datos
    .tip = Los paquetes de datos de este mundo.
space-what-world-rest = El resto
    .tip = Los demás archivos del mundo: su imagen, sus ajustes y carpetas de mods.
space-after-leftover = El mod que lo necesitaba no está en el juego. Si lo vuelves a instalar, lo crea otra vez.
space-dim-overworld = Mundo superior
space-dim-nether = El Nether
space-dim-end = El End
space-in-world = en el mundo “{ $name }”
space-in-world-full = { $what } en el mundo “{ $name }”
space-world-open = Detalles
    .tip = Abrir la ventana del mundo: qué ocupa espacio en él y qué se puede liberar

space-free-title = Se puede liberar
space-free-hint = Solo lo que se vuelve a crear solo, lo que dejaron mods quitados y lo viejo. Marca qué quitar.
space-free-button = Liberar { $size }
space-free-none = No hay nada que liberar: ni cachés que se vuelven a crear solas, ni restos de mods quitados, ni archivos viejos.

space-ask = ¿Borrar { $size } para siempre?
    .text = Esto no irá a “{ history-title }”: no se podrá deshacer.
space-ask-go = { common-delete-forever }
space-ask-wait = Espera un par de segundos y mira qué se va
space-ask-game = Primero cierra el juego
    .text = Mientras el juego está abierto, estos archivos están en uso. El botón se activa cuando se cierre el juego.
space-ask-setting = ¿Cambiar un ajuste de { $name }?
    .text = El archivo de ajustes viejo se guarda en “{ history-title }”: se podrá recuperar.
    .ok = Cambiar
space-ask-row = { $setting }: { $then }
space-ask-was = Ahora: { $was }
space-freed = Liberado { $size }
space-locked = No se pudo borrar: los archivos están en uso. Cierra el juego y prueba otra vez.
space-not-batch = Eso no es una copia de “{ history-title }”: no lo borro.

space-hint-land = { $name } crea terreno nuevo hasta { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } alrededor del jugador. El terreno de esos mundos ya ocupa { $size }.
    .more = Lo dice el propio mod en sus ajustes: por eso crecen los archivos del mundo. El terreno ya creado se queda, elijas lo que elijas.
space-hint-store = { $name } guarda una reserva de terreno lejano sin límite: ahora { $size }.
    .more = El mod dice que esa reserva puede ser tan grande como el propio mundo. Es terreno lejano ya preparado: puedes borrarlo arriba y el mod lo prepara otra vez.
space-hint-store-cap = { $name } guarda una reserva de terreno lejano de hasta { $cap }: ahora { $size }.
space-hint-gen = { $name } construye la imagen lejana de Voxy hasta { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } alrededor del jugador. La imagen de Voxy en todos los mundos ya ocupa { $size }.
    .more = Para eso no crea [chunks](term-chunk) del mundo, lo dice el propio mod: solo crece la carpeta de Voxy.
    .ticket = La construye con los [chunks](term-chunk) normales del juego, pero no los guarda en el mundo: solo crece la carpeta de Voxy.
space-hint-detail = { $name } construye un anillo detallado de terreno lejano de { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } de ancho. La imagen de Voxy en todos los mundos ya ocupa { $size }.
    .more = El mod dice que un anillo así puede ocupar varios gigabytes por cada 100 [chunks](term-chunk) de ancho.
space-hint-set = Poner: { $value }
space-hint-tune = Abrir los ajustes del mod
    .tip = Buscar este ajuste entre todos los ajustes del mod
space-hint-file = Mostrar el archivo de ajustes
space-value-chunks = { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
space-value-land-off = No crear
space-value-store-off = Desactivar la reserva
space-value-gen-off = No construir
space-value-ring-off = Sin anillo
space-value-unlimited = Sin límite
space-value-cap = Hasta { $size }
space-gb = { $n } GB
space-value-now = { $value }, ahora
space-about-now = Así está ahora.
space-about-land-off = No se creará terreno nuevo. A lo lejos, { $name } mostrará solo el terreno que ya existe en el mundo.
space-about-land = Se creará terreno hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    } alrededor, es decir, { $blocks } { $blocks ->
        [one] bloque
       *[other] bloques
    } en cada dirección.
space-about-gen = La imagen se construirá hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    } alrededor, es decir, { $blocks } { $blocks ->
        [one] bloque
       *[other] bloques
    } en cada dirección.
space-about-less = Un área { $k } { $k ->
        [one] vez
       *[other] veces
    } más pequeña que ahora: se usará menos espacio.
space-about-more = Un área { $k } { $k ->
        [one] vez
       *[other] veces
    } más grande que ahora: se usará más espacio.
space-about-bit-less = Un área un poco más pequeña que ahora.
space-about-bit-more = Un área un poco más grande que ahora.
space-about-voxy-same = Tanto como dibuja Voxy.
space-about-voxy-far = Voxy dibuja solo hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }: lo que está más lejos ocupará espacio, pero no se verá.
space-about-default = Así lo pone el propio mod cuando acabas de instalarlo.
space-about-gen-off = Voxygen no construirá nada. A lo lejos solo estará lo que viste tú.
space-about-gen-off-vss = Voxygen no construirá nada. A lo lejos estará lo que viste tú y lo que envió { $name }.
space-about-store-off = El mod dejará de guardar la reserva y preparará el terreno lejano de nuevo cada vez. La reserva ya hecha se queda en el disco hasta que la borres.
space-about-unlimited = La reserva crece sin límite: el mod dice que puede ser tan grande como el propio mundo.
space-about-cap = El mod tendrá listo como máximo { $size } de terreno lejano y preparará el resto de nuevo cuando haga falta. Eso es trabajo extra para el ordenador.
space-about-cap-slow = El mod quita lo que sobra poco a poco, no de golpe. Para liberar el espacio enseguida, borra la reserva de arriba: el mod la prepara otra vez, pero ya no más grande que esto.
space-about-detail-off = Sin anillo detallado: justo después del radio empieza el horizonte tosco.
space-about-detail = Un anillo detallado de { $n } { $n ->
        [one] chunk
       *[other] chunks
    } de ancho.
space-about-narrower = Es más estrecho que ahora: ocupará menos espacio.
space-about-wider = Es más ancho que ahora: ocupará más espacio.
space-knob-land = Radio de { $name }
space-knob-store = Reserva de { $name }
space-knob-gen = Radio de { $name }
space-knob-detail = Anillo detallado de { $name }
space-far-title = Cómo funciona el terreno lejano
space-far-you = Tú
space-far-view = La distancia de renderizado normal del juego
    .line = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Es el mundo de verdad, lo dibuja el propio juego.
space-far-voxy = La imagen lejana de Voxy
    .line = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Es solo una imagen: el mundo en sí no cambia.
space-far-vss-make = { $name } crea terreno de verdad
    .line = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Son chunks nuevos del mundo: sus archivos crecen por ellos.
space-far-vss-send = { $name } envía terreno lejano
    .line = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, solo el terreno que ya existe en el mundo.
space-far-gen = { $name } construye una imagen para Voxy
    .line = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Para eso no se crean chunks del mundo.
    .ticket = Hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, con los chunks normales, pero no se guardan en el mundo.
space-far-scale = Los círculos no están a escala: si no, la distancia de renderizado normal sería un punto.
space-why-title = Qué son estos archivos y qué pasa si los borras
space-why-land = El terreno del mundo — { $size }
    .what = Es el mundo en sí: todo lo que viste y construiste.
    .vss = { $name } también añade aquí el terreno nuevo que crea a lo lejos, hasta { $n } { $n ->
        [one] chunk
       *[other] chunks
    } alrededor.
    .after = Modivi no propone borrarlo: es tuyo.
space-why-voxy = La imagen lejana de Voxy — { $size }
    .what = Una imagen del mundo a lo lejos, para ver lejos. El mundo en sí no cambia en ella.
    .after = Si la borras, el mundo se queda como estaba. Cerca de ti, Voxy vuelve a construir la imagen mientras juegas.
    .vss = Para que { $name } envíe el terreno lejano otra vez, en sus ajustes (en los ajustes de gráficos) hay un botón “Re-download Terrain”.
    .gen = { $name } vuelve a construir su parte por sí mismo: Modivi también quita su lista de lo que ya construyó.
space-why-store = Reserva de { $name } — { $size }
    .what = Terreno lejano ya preparado, para enviarlo a Voxy más rápido. El mundo en sí no cambia por esto.
    .after = Si la borras, el mundo y la imagen de Voxy se quedan como estaban. El mod prepara la reserva otra vez cuando vuelva a enviar terreno.
space-why-dh = Distant Horizons — { $size }
    .what = Una imagen del mundo a lo lejos para Distant Horizons. El mundo en sí no cambia en ella.
    .after = Si la borras, el mundo se queda como estaba y Distant Horizons construye la imagen otra vez.
space-why-trim = El recorte y estos archivos
    .text = El recorte quita solo los chunks del mundo donde casi nadie ha estado. Las imágenes lejanas y las reservas de los mods son archivos aparte: el recorte no los toca y todo lo lejano se sigue viendo.
    .vss = Pero el terreno que creó { $name } son chunks de verdad: el recorte puede quitarlos, y el mod los creará otra vez mientras la creación esté activada y el radio sea el mismo. Por eso primero reduce el radio de arriba.

space-home = Se pueden liberar { $size }: cachés de mods y archivos viejos.

space-big = Los mods y paquetes más grandes
    .hint = Si alguno no te hace falta, ábrelo y pulsa “{ pages-remove }”.

space-others = Otros launchers
    .about = Sus juegos están en sus propias carpetas. Para ver un juego en detalle, ábrelo aquí.
space-others-shared = Archivos comunes: versiones del juego, bibliotecas, Java
space-others-shown = abierto ahora
space-others-open = Abrir
    .tip = Mostrar este juego en Modivi
space-official = Launcher oficial

space-world-total = El mundo ocupa { $size }
space-world-caches = de eso, cachés de mods — { $size }
space-what-downloads = Descargas sin terminar
    .tip = Partes de archivos cuya descarga se cortó. Si se reintenta, Modivi seguirá desde ellas.
    .after = Si se reintenta esa descarga, empezará desde el principio.
