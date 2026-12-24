pages-remove = Quitar
pages-switch-on = Activar
    .tip = Volver a activarlo. El archivo no ha ido a ningún sitio: simplemente volverá a funcionar.
pages-switch-off = Desactivar
    .tip = Desactivarlo sin borrar el archivo. Para volver a activarlo, usa este mismo interruptor.
pages-other-versions = Otras versiones
pages-update = Actualizar{ $tag }
pages-new-version-tip = Versión nueva: { $version }
pages-try-off-tip = Lo desactivo sin borrarlo. Si el crasheo desaparece, la culpa es suya. Para volver a activarlo, un botón
pages-pill-off = desactivado
pages-pill-gone = quitado de Modrinth
pages-pill-unknown = no es de Modrinth
pages-opens-in-browser = Se abrirá en el navegador

pages-tab-mods = Mods
pages-tab-mods-about = Los mods añaden cosas nuevas al juego. Pulsa un mod y se abre su página con imágenes y descripción.
pages-tab-libraries = Bibliotecas
pages-tab-libraries-about = Bibliotecas: no añaden nada por sí solas, pero sin ellas otros mods no funcionan.
pages-tab-packs = Paquetes de recursos
pages-tab-packs-about = Cambian las imágenes y los sonidos. Los que están activados ahora en el juego tienen el interruptor verde a la derecha.
pages-tab-shaders = Shaders
pages-tab-shaders-about = Hacen una luz y unas sombras preciosas (hace falta el mod Iris). Solo puede haber uno activado.
pages-tab-datapacks = Paquetes de datos
pages-tab-datapacks-about = Viven dentro de los mundos: cada mundo tiene los suyos. Se activan en el propio juego (al crear un mundo o con el comando /datapack).
pages-tab-crashes-about = Analizo los informes de crasheos: qué falló, qué mods tienen que ver y qué probar. Los crasheos iguales van juntos.
pages-tab-upgrade = Nueva versión del juego
pages-tab-upgrade-about = ¿Vas a actualizar Minecraft? Mira de antemano qué mods ya salieron para la versión nueva y, cuando estés listo, pasa a ella con un solo botón.

pages-state-errors = Puede que el juego no arranque
pages-state-errors-text = { $n ->
        [one] Se encontró { $n } problema
       *[other] Se encontraron { $n } problemas
    }. { $how ->
        [all] { $n ->
            [one] Tiene a la derecha un botón que lo arregla.
           *[other] Cada uno tiene a la derecha un botón que lo arregla.
        }
        [off] Cada uno tiene un botón a la derecha. Lo que Modivi no puede arreglar solo, el botón lo desactiva: el mod se queda en su sitio y puedes volver a activarlo.
       *[some] Donde hay un botón a la derecha, ese botón lo arregla. Para los demás, el propio problema dice qué hacer.
    }
pages-state-crashed = El juego crasheó hace poco
pages-state-crashed-text = Mira en “Crasheos”: ahí está el análisis, qué falló, quién tiene que ver y qué probar.
pages-state-warns = Hay cosas que arreglar
pages-state-warns-text = { $how ->
        [some] Seguramente el juego arrancará, pero algunas cosas conviene arreglarlas.
       *[other] Seguramente el juego arrancará, pero algunas cosas conviene arreglarlas: cada problema de abajo tiene su botón.
    }
pages-off-tip = Modivi no puede arreglar esto solo. El mod se desactiva y su archivo se queda donde está: puedes volver a activarlo con su interruptor en “{ main-nav-build }”.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }
pages-state-missing = No se encontró el juego
pages-state-missing-text = Elige una versión de Minecraft en el lanzador e iníciala al menos una vez.
pages-state-ok = Todo listo para jugar
pages-state-ok-text = El juego debería arrancar sin sorpresas.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = Arrancará el Minecraft normal: los mods se quedan en su carpeta y no funcionarán.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = No hay archivos dañados. Modivi no sabe qué les falta a los mods de Minecraft 1.12 y anteriores: los propios mods no siempre lo indican.

pages-home-play = Jugar
pages-home-play-anyway = Jugar igualmente
pages-home-fix-all = Arreglarlo todo
    .tip = Aplicaré las soluciones disponibles, excepto las de mods fijados o cambios en cola.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Arreglar
pages-home-crash-look = Ver el crasheo
pages-home-todo = Qué hacer
pages-home-crash = El juego crasheó el { $when }
    .text = El análisis ya está listo: qué falló y qué probar.
    .button = Verlo
pages-ups-new = Hay versiones nuevas: { $n }
    .text = Antes de actualizar comprobaré cuáles funcionan con tus otros mods.
    .button = Comprobar y actualizar
pages-ups-can = { $kind ->
        [mods] { $n ->
            [one] Se puede actualizar { $n } mod
           *[other] Se pueden actualizar { $n } mods
        }
        [packs] { $n ->
            [one] Se puede actualizar { $n } paquete de recursos
           *[other] Se pueden actualizar { $n } paquetes de recursos
        }
        [shaders] { $n ->
            [one] Se puede actualizar { $n } shader
           *[other] Se pueden actualizar { $n } shaders
        }
        [datapacks] { $n ->
            [one] Se puede actualizar { $n } paquete de datos
           *[other] Se pueden actualizar { $n } paquetes de datos
        }
       *[files] { $n ->
            [one] Se puede actualizar { $n } archivo
           *[other] Se pueden actualizar { $n } archivos
        }
    }
    .text = { $held ->
        [0] No es obligatorio. Antes de actualizar te mostraré las novedades.
        [one] Otra versión nueva ({ $held }) todavía no funciona con tus otros mods.
       *[other] Otras { $held } versiones nuevas todavía no funcionan con tus otros mods.
    }
    .button = Actualizar { $n }
pages-ups-held = Versiones nuevas que todavía no encajan: { $n }
    .text = No funcionan con tus otros mods. Cuando salga algo nuevo, volveré a comprobarlo.
    .button = ¿Por qué?
    .tip = Te mostraré qué mods lo impiden y qué puedes hacer
pages-ups-look = Ver
pages-held = La versión nueva todavía no encaja
    .tip = La versión { $version } no funciona con tus otros mods. Haz clic y te muestro por qué
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $n } de { $all } { $all ->
        [one] actualización elegida
       *[other] actualizaciones elegidas
    }
    .text = Antes de actualizar te mostraré las novedades.
    .button = Actualizar elegidos { $n }
pages-home-worlds = Tus mundos
    .about = Cada mundo recuerda qué mods necesita
    .folder = Carpeta del mundo: “{ $folder }”
pages-home-played = Jugaste { $when }
pages-home-world-open = Editar / comprobar
pages-home-world-ok = Todos los mods están
    .tip = Todos los mods con los que se jugó en este mundo están instalados y activados.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Necesita mods
    .tip = No entres en este mundo sin mods: todo lo que venga de ellos se perderá. Primero elige arriba una versión del juego con mods.
pages-home-world-lacking = { $n ->
        [one] Falta { $n } mod
       *[other] Faltan { $n } mods
    }
    .tip = Por ahora no entres en este mundo: todo lo que venga de esos mods se perderá. Hacen falta: { $names }. El botón que lo arregla está arriba, en “Qué hacer”.
pages-home-last = { $what } — { $when }
pages-home-undo = Deshacer
    .tip = Dejarlo como estaba. Antes te mostraré qué volverá exactamente.
pages-home-history = Todo el historial
pages-build-about = Todo lo que hay en el juego { $game }
pages-build-add = Añadir algo nuevo
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod desde archivo…
    .tip = Instalaré tu propio mod desde un archivo .jar, por ejemplo uno descargado de la página del autor. Primero lo revisaré y solo después te preguntaré. También puedes arrastrar el archivo a la ventana.
pages-build-file-pack = Paquete de recursos desde archivo…
    .tip = Instalaré un paquete de recursos desde un archivo .zip, por ejemplo uno descargado de la página del autor. Tu archivo se queda donde está. También puedes arrastrar el archivo a la ventana.
pages-build-file-shader = Shader desde archivo…
    .tip = Instalaré un shader desde un archivo .zip, por ejemplo uno descargado de la página del autor. Tu archivo se queda donde está. También puedes arrastrar el archivo a la ventana.
pages-show-updates-n = Con actualizaciones · { $n }
pages-update-all = Actualizar todo { $n }
    .tip = Actualizaré los archivos activos de esta pestaña. Primero te mostraré las novedades.
pages-libraries-fold = Bibliotecas · { $n }
    .show = Mostrar
    .hide = Ocultar

pages-notes = Solo para que lo sepas: no hace falta tocarlo
pages-notes-hint = Marca lo que quieras quitar: pueden ser varios a la vez
pages-notes-unused = Bibliotecas que sobran
    .count = { $n } { $n ->
        [one] biblioteca que sobra
       *[other] bibliotecas que sobran
    }
    .why = Son para otros mods, pero ahora ninguno las usa. Puedes quitarlas.
pages-notes-unknown = Mods que no son de Modrinth
    .count = { $n } { $n ->
        [one] mod que no es
       *[other] mods que no son
    } de Modrinth
    .why = ¿Los descargaste tú, de CurseForge, GitHub o la web del autor? Entonces todo está bien. Si no te acuerdas de dónde, mejor quítalos.
pages-notes-old = Llevan mucho sin actualizarse
    .count = { $n } sin actualizarse desde hace mucho
    .why = Mientras funcionen, todo bien. Si dejan de funcionar, el botón “{ care-similar }” ayuda a encontrar un reemplazo.
pages-notes-rest = Lo demás
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] nota
           *[other] notas
        }
       *[no] y { $n } más
    }
pages-notes-years = Hace más de { $years ->
        [1] un año
       *[other] { $years } años
    }
pages-notes-archived = Sus autores ya no lo desarrollan
pages-notes-folder = Carpeta “{ $folder }” dentro de la carpeta “{ $mods }”
    .why = Dentro hay { $n } { $n ->
        [one] mod
       *[other] mods
    }: el juego no carga mods de las subcarpetas
pages-notes-loader = Salió { $loader } { $version }
    .why = Tienes { $have }.{ $how ->
        [launcher] {" "}Lo instala { $launcher }: puedes actualizarlo en los ajustes de la instancia.
        [own] {" "}Parece que esta versión del juego se configuró a mano, por eso Modivi no la cambia: el instalador pone una nueva al lado, sin lo añadido aquí.
       *[here] {""}
    } No es obligatorio actualizar, pero algunos mods nuevos lo piden
pages-notes-format = { $kind ->
        [data] Paquete de datos del mundo “{ $world }” para otra versión del juego: puede que no funcione. Ahora está desactivado
       *[pack] Para otra versión del juego: algunas imágenes pueden verse mal. Ahora está desactivado
    }
pages-notes-over = Reemplaza { $n } { $n ->
        [one] imagen
       *[other] imágenes
    } de “{ $other }”. Es normal: así funcionan los paquetes
pages-notes-server = Solo sirve para servidores: en el juego normal no hace nada
pages-notes-clash = Puede llevarse mal con “{ $other }”, según el autor de uno de los dos
pages-notes-stray = Está en la carpeta “{ $folder }”. El juego no lo necesita y no molesta
pages-notes-gone = Activado en el juego, pero falta su archivo. Al iniciarse, el propio juego lo quitará de la lista
pages-notes-similar-tip = Abriré la página del mod donde están los mods parecidos
pages-remove-tip = { $n ->
    [1] El archivo no se borra: puedes dejarlo como estaba en “{ history-title }”
   *[other] Los archivos no se borran: puedes dejarlos como estaban en “{ history-title }”
}
pages-issue-mod-page = Web del mod
pages-issue-mod-page-tip = Abriré en el navegador el sitio que indica el propio archivo del mod:
    { $url }

pages-issue-loader-site = Sitio de { $loader }
pages-issue-loader-site-tip = Abriré en el navegador el sitio de { $loader }. Descarga allí el instalador, ejecútalo y elige { $place ->
        [server] { common-install-server } y luego la carpeta de este servidor. El instalador avisará de que no está vacía: es normal
       *[game] { common-install-client }
    }. Tus mods se quedarán donde están.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Abriré en el navegador el sitio de { $loader }. Descarga allí el instalador y ejecútalo: la versión nueva aparecerá en el launcher junto a esta. Tus mods se quedarán donde están.
    { $url }

pages-search-hint = { $tab ->
    [packs] Buscar en paquetes de recursos ({ $keys })
    [shaders] Buscar en shaders ({ $keys })
    [datapacks] Buscar en paquetes de datos ({ $keys })
   *[mods] Buscar en mods ({ $keys })
}
pages-found = Se muestran { $shown } de { $all }
pages-found-layout = Se muestran { $shown } de { $all }. Parece que estaba puesta otra distribución del teclado: busco “{ $query }”.
pages-show-all = Todos
pages-show-updates = Con actualizaciones
pages-show-off = Desactivados
pages-show-unknown = No son de Modrinth
pages-mismatch = Un mod necesita otra versión de Minecraft.
pages-clash = Dos mods no funcionan juntos.
pages-separate = Actualización normal. El problema con { $name } seguirá ahí.
pages-problems = Con problemas
pages-no-problems = No se encontraron problemas
pages-sort-problems = Problemas primero
pages-review = Revisar
pages-later = Para después
pages-sort-name = Por nombre
pages-sort-newest = Los nuevos primero
pages-sort-biggest = Los grandes primero
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Cómo mostrar
pages-view-list = Solo una lista
pages-view-series = Series y complementos
pages-view-authors = Por autores
pages-view-categories = Por categorías
pages-bulk-hint = — marca con las casillas para activar, desactivar o actualizar varios a la vez
pages-bulk-update = Actualizar ({ $n })

pages-empty-none = { $tab ->
    [packs] Aún no hay paquetes de recursos
    [shaders] Aún no hay shaders
    [datapacks] Aún no hay paquetes de datos
   *[mods] Aún no hay mods
}
pages-empty-find = { $tab ->
    [packs] Buscar paquetes de recursos
    [shaders] Buscar shaders
    [datapacks] Buscar paquetes de datos
   *[mods] Buscar mods
}
pages-empty-found = { $tab ->
    [packs] Ningún paquete de recursos coincide con “{ $query }”
    [shaders] Ningún shader coincide con “{ $query }”
    [datapacks] Ningún paquete de datos coincide con “{ $query }”
   *[mods] Ningún mod coincide con “{ $query }”
}
    .text = Revisa cómo está escrito o busca algo nuevo en Modrinth.
pages-empty-found-in = { $tab ->
    [packs] En “{ $filter }”, ningún paquete de recursos coincide con “{ $query }”
    [shaders] En “{ $filter }”, ningún shader coincide con “{ $query }”
    [datapacks] En “{ $filter }”, ningún paquete de datos coincide con “{ $query }”
   *[mods] En “{ $filter }”, ningún mod coincide con “{ $query }”
}
pages-empty-show = { $show ->
    [updates] No hay actualizaciones: aquí todo está al día
    [off] No hay nada desactivado: aquí todo está activado
   *[unknown] Aquí todo es de Modrinth
}
pages-empty-show-all = Mostrar todo
pages-empty-all = { $tab ->
    [packs] Buscar en todos los paquetes de recursos ({ $n })
    [shaders] Buscar en todos los shaders ({ $n })
    [datapacks] Buscar en todos los paquetes de datos ({ $n })
   *[mods] Buscar en todos los mods ({ $n })
}
pages-empty-clear = Borrar la búsqueda
pages-empty-catalog = Buscar “{ $query }” en Modrinth

pages-group-world = Mundo “{ $name }”
pages-group-series = Serie “{ $name }”
pages-group-addons = “{ $name }” y complementos
pages-group-other-authors = Otros autores
pages-group-no-category = Sin categoría
pages-group-alone = Por su cuenta

pages-row-spare = copia de más: al lado está la { $version }, y el juego usará solo una
pages-row-not-mod = no parece un mod: el juego no lo cargará
pages-row-not-mod-why = no parece un mod: el juego no lo cargará ({ $why })
pages-row-unused = ahora no lo necesita nadie
pages-row-needed = hace falta para: { $names }
pages-row-remove-tip = Lo pondré en la copia de seguridad: puedes dejarlo como estaba en “{ history-title }”
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = No hubo crasheos
pages-crashes-none-text = Si el juego se cierra de golpe, aquí aparecerá qué falló, qué mods tienen que ver y qué probar.
pages-crashes-calm = Ahora todo está tranquilo
pages-crashes-calm-text = Los últimos crasheos ya no se repitieron. Abajo, lo que pasó entonces, por si acaso.
pages-crashes-fresh = El juego crasheó hace poco: { $n } { $n ->
        [one] causa
       *[other] causas
    }
pages-crashes-fresh-text = Los crasheos iguales van juntos. De cada uno: qué falló, qué mods tienen que ver y qué probar.
pages-crashes-old = Crasheos viejos: ya no se repitieron ({ $n })
pages-crashes-new = El juego crasheó. Qué falló y qué probar: en “{ main-nav-crashes }”.
pages-crashes-new-startup = El juego no arrancó. Por qué y qué hacer: en “{ main-nav-crashes }”.

pages-crash-report = El juego crasheó{ $n ->
        [1] {""}
       *[other] {" "}{ $n } veces
    }
pages-crash-startup = El juego no arrancó{ $n ->
        [1] {""}
       *[other] {" "}{ $n } veces
    }
pages-crash-driver = Falló el controlador de la tarjeta gráfica{ $n ->
        [1] {""}
       *[other] {" "}{ $n } veces
    }
pages-crash-memory-out = Al ordenador se le acabó la memoria{ $n ->
        [1] {""}
       *[other] {" "}{ $n } veces
    }

pages-crash-open-log = Abrir el registro
pages-crash-open-report = Abrir el informe
pages-crash-open-tip = Se abrirá en el Bloc de notas
pages-crash-open-gz-tip = Mostraré el archivo en su carpeta: está comprimido
pages-crash-where = Dónde falló: { $kind ->
        [block] bloque
        [mob] criatura
        [item] objeto
       *[picture] imagen
    } “{ $name }”
pages-crash-suspects = Quién tiene que ver
pages-crash-pack = paquete de recursos: cambia justo lo que hizo fallar el juego y estaba activado entonces
pages-crash-pack-off-tip = Desactivaré el paquete en las opciones del juego. Para volver a activarlo, un botón
pages-crash-calm = Después de esto jugaste { $n } { $n ->
        [one] vez
       *[other] veces
    } más, y el crasheo no se repitió.
pages-crash-after = Los crasheos empezaron después de cambios de { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}y { $rest } más
    }. Si antes todo funcionaba, déjalo como estaba.
pages-crash-undo = Dejar como estaba
pages-crash-changed-since = Después de este crasheo ya cambiaste mods ({ $ago }). Entra al juego y comprueba si se repite.
pages-crash-later = Después de esto el juego arrancó, pero todavía no hubo una partida en la que entraras a un mundo y salieras tranquilo. En cuanto la haya, este crasheo pasará a los viejos.
pages-crash-came-back = Este crasheo ya desapareció una vez y luego volvió.
pages-crash-details = Detalles
pages-crash-hide = Ocultar en Inicio
pages-crash-show = Mostrar en Inicio
pages-crash-started = El juego se ha iniciado desde entonces.
pages-crash-shaders = Shaders durante los crasheos: { $list }
pages-crash-shaders-off = desactivados
pages-crash-memory = El juego tenía hasta { $memory } de memoria
pages-crash-mib = MB
pages-crash-times = Cuándo: { $list }

pages-changed-none = Desde la última partida sin crasheo ({ $calm }) los mods y los paquetes de recursos no cambiaron.
pages-changed-head = Qué cambió desde la última partida sin crasheo ({ $calm })
pages-changed-pack-on = Activado el paquete de recursos “{ $name }”
pages-changed-pack-off = Desactivado el paquete de recursos “{ $name }”
pages-changed-added-mod = Añadido el mod “{ $name }” { $version }
pages-changed-added-library = Añadida la biblioteca “{ $name }” { $version }
pages-changed-removed-mod = Quitado el mod “{ $name }”
pages-changed-removed-library = Quitada la biblioteca “{ $name }”
pages-changed-version = “{ $name }”: tenía la versión { $then } y ahora tiene la { $now }
pages-changed-suspect = también tiene que ver con el crasheo
pages-changed-versions-tip = Puedes volver a la versión anterior, { $version }
pages-changed-more = y { $n } { $n ->
        [one] cambio más
       *[other] cambios más
    }

pages-tip-memory = Poner { $gb } GB
pages-tip-memory-tip = Cambiaré la memoria en tu instalación del launcher. Puedes dejarlo como estaba en “{ history-title }”
pages-tip-copy-path = Copiar la ruta
pages-tip-copied = Copiada
pages-tip-graphics = Ajustes de gráficos
pages-tip-graphics-tip = Se abrirá la configuración de gráficos de Windows
pages-tip-versions-tip = Instalar otra versión de este mod
pages-tip-cleanup-tip = Cuánto espacio ocupa cada cosa, y borrar lo viejo

pages-why-named = lo nombró el cargador de mods
pages-why-owner = { $kind ->
        [block] es su bloque
        [mob] es su criatura
        [item] es su objeto
        [picture] es su imagen
       *[other] es cosa suya
    }
pages-why-code = su código estaba funcionando cuando ocurrió el error
pages-why-mixin = metió su código en el juego justo donde falló
pages-why-engine = por él pasan casi todos los errores: él casi nunca tiene la culpa
pages-why-gone = ahora no está instalado
pages-why-updated = se actualizó desde entonces: tenía { $then } y ahora { $now }

pages-authors-looking = Buscando si los autores del mod conocen este error…
pages-authors-search = Buscar entre los autores del mod
pages-authors-search-tip = Buscaré informes de errores parecidos en la página del mod en GitHub
pages-authors-error = No se pudo buscar entre los autores: { $error }
pages-authors-none = No se encontraron informes parecidos entre los autores del mod.
pages-authors-open = Abrir la página de errores del mod
pages-authors-open-tip = Ahí puedes contarles el crasheo a los autores
pages-authors-known = Los autores del mod conocen este error
pages-authors-alike = Los autores del mod tienen algo parecido: quizá sea este
pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] aún sin arreglar
        [fixed] marcado como arreglado: ayudará una versión nueva del mod
       *[closed] cerrado sin arreglo
    } · actualizado el { $when }

pages-settings-mod-tip = Los ajustes de este mod: los mismos que tiene el propio mod
pages-settings-shader-tip = Los ajustes de este shader: los mismos que en Iris

pages-one-shader = Elige un solo shader. Solo se puede usar uno a la vez.

pages-fix-wait = Las soluciones ya están en la cola o las versiones están fijadas.
