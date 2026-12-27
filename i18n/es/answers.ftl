answers-fix = Resolver problemas
answers-install = Instalar y configurar mods
answers-files = Mundos, archivos y gráficos
answers-more = Multijugador y controles
answers-empty = Sin resultados. Prueba con “fallo”, “deshacer” o “tecla”.
answers-blocked = Cierra la ayuda y termina los cambios pendientes antes de cambiar de sección.
answers-walk = Recorrido por Modivi
answers-noqueue = La cola está vacía. Verás el progreso al instalar algo.
answers-results = Preguntas relacionadas
answers-tip = Ten en cuenta
answers-glossary = En el glosario
answers-back = Volver a la lista
answers-stop = cómo por qué no puedo mi juego mod mods el la los las de un una en para se que al

answers-crash = ¿Por qué no arranca el juego?
    .words = { main-nav-crashes } fallo error inicio minecraft cierra abre crashea
    .answer = Revisa los errores en “{ main-nav-home }”. Si Minecraft se cerró, comprueba el último fallo.
    .steps = Pulsa “{ main-refresh }”. Compara la versión y el cargador con los requisitos del mod.
        En “{ main-nav-crashes }”, compara la hora con los últimos cambios. Si acabas de actualizar, revisa “{ history-title }”.
    .note = Modivi analiza informes y registros locales. Algunos fallos no dejan rastro. Comprueba la instalación elegida. Ocultar el aviso en “{ main-nav-home }” no borra el informe.
    .open = { tour-open } · { main-nav-crashes }

answers-undo = ¿Cómo recupero la versión anterior de un mod?
    .words = { history-title } volver atrás deshacer actualización restaurar copia antigua historial
    .answer = Si Modivi guardó una copia al actualizar el mod, puedes recuperar todos los archivos de ese cambio.
    .steps = Cierra Minecraft. Abre la actualización en “{ history-title }” y revisa versiones y archivos.
        Pulsa la flecha “{ history-undo }” y confirma. La restauración también queda registrada.
    .note = Deshaz primero los cambios posteriores en esos archivos para evitar duplicados. Sin copia, consulta “{ pages-other-versions }” en la página del mod.
    .open = { tour-open } · { history-title }

answers-library = ¿Por qué necesito otro mod?
    .words = { main-nav-build } dependencia biblioteca falta requiere fabric api
    .answer = Una biblioteca aporta código que otros mods necesitan aunque no veas cambios.
    .steps = Abre el mod en “{ main-nav-build }”. Compara “{ page-fact-requires }” con la descarga adicional.
        Abre la biblioteca en “{ pages-tab-libraries }”. “{ page-fact-needed-by }” indica qué mods dependen de ella.
    .note = Si falta, busca en “{ main-nav-home }” una solución para tu versión y cargador.
    .open = { tour-open } · { main-nav-build }

answers-queue = ¿Cómo reanudo una descarga interrumpida?
    .words = { queue-title } cola pausa atascada reintentar conexión
    .answer = La barra indica si falta conexión o si Minecraft sigue abierto.
    .steps = Pulsa “{ queue-more }”. Según el aviso, cierra el juego o recupera la conexión.
        Tras una pausa, pulsa “{ queue-go-on }”. Si hubo un fallo, usa la opción de reintento cuando aparezca.
    .note = Solo se repiten las acciones fallidas. Los archivos instalados se conservan.
    .open = { tour-open } · { queue-title }

answers-speed = ¿Cómo mejoro los FPS?
    .words = { speed-title } lento tirones lag rendimiento acelerar memoria RAM
    .answer = Reducir la distancia de renderizado aligera la carga.
    .steps = En “{ main-nav-more }”, abre “{ speed-title }” y consulta “{ speed-distance }”.
        Aplica los valores sugeridos o pulsa “{ speed-install }” junto a un mod compatible. Compara tras reiniciar.
    .note = Si faltan ajustes, inicia y cierra el juego una vez. Puedes revertirlos en “{ history-title }”.
    .open = { tour-open } · { speed-title }

answers-issues = ¿Alguien ha comunicado este fallo?
    .words = { main-nav-crashes } github autores error conocido similar bug
    .answer = En ciertos casos Modivi busca informes similares en GitHub. Si el cargador impide el inicio, Modivi analiza el registro local sin buscar en GitHub.
    .steps = Abre “{ main-nav-crashes }”. La búsqueda es automática para fallos actuales. Para los antiguos pulsa “{ pages-authors-search }” si aparece.
        Abre un resultado y compara el error y las versiones. Una coincidencia no demuestra la causa.
    .note = GitHub recibe palabras del error y el nombre del método, sin el registro completo. Sin resultados, revisa los cambios recientes.
    .open = { tour-open } · { main-nav-crashes }

answers-game = ¿Cómo cambio de instalación de Minecraft?
    .words = { games-title } perfil carpeta lanzador prism modrinth faltan
    .answer = La instalación determina los mods, mundos y copias que ves.
    .steps = Si hay varias instalaciones, pulsa el nombre sobre “{ main-play }”. Comprueba el lanzador y la versión.
        Pulsa “{ games-show }” en la instalación y revisa “{ main-nav-build }”.
    .note = Si falta, créala en el lanzador y pulsa “{ games-again }”.
    .open = { tour-open } · { games-title }

answers-quiz = ¿Con qué mods empiezo?
    .words = { quiz-title } principiante primeros cargador fabric forge
    .answer = El asistente recomienda mods según tu versión y preferencias.
    .steps = Abre “{ quiz-title }”. Si te lo pide, elige un cargador y pulsa “{ quiz-next }”.
        Marca un objetivo como “{ quiz-faster }”. Revisa la lista y confirma la instalación con “{ quiz-ok }”.
    .note = Sin sugerencias, comprueba la conexión a Modrinth o consulta “{ main-nav-catalog }”.
    .open = { tour-open } · { quiz-title }

answers-catalog = ¿Cómo instalo un mod por su nombre?
    .words = { main-nav-catalog } catálogo descargar buscar modrinth filtros
    .answer = El catálogo muestra versiones para tu juego.
    .steps = Escribe el nombre en “{ main-nav-catalog }”, pulsa Enter y lee la descripción.
        Pulsa “{ catalog-install }”. Revisa los archivos adicionales antes de confirmar. Comprueba después “{ main-nav-build }”.
    .note = ¿Sin resultados? Prueba “{ catalog-reset }” y revisa “{ catalog-hide }”. Quizá falte una versión para tu cargador.
    .open = { tour-open } · { main-nav-catalog }

answers-mods = ¿Cómo desactivo un mod sin borrarlo?
    .words = { main-nav-build } activar quitar instalado jar actualizar
    .answer = El interruptor conserva el archivo, pero el juego no cargará el mod la próxima vez.
    .steps = Desactiva el mod en “{ main-nav-build }” y lee los avisos sobre los mundos.
        En “{ pages-show-off }” puedes volver a activarlo. Su página también ofrece “{ pages-other-versions }”.
        Para actualizar, elige “{ pages-show-updates }”. Revisa las novedades antes de instalar.
    .note = No abras un mundo que lo necesite. Podrías perder bloques y objetos para siempre.
    .open = { tour-open } · { main-nav-build }

answers-upgrade = ¿Funcionarán mis mods si actualizo Minecraft?
    .words = { pages-tab-upgrade } compatibilidad cambiar versión migrar
    .answer = Comprueba las versiones disponibles sin instalar nada.
    .steps = En “{ main-nav-more }”, abre “{ pages-tab-upgrade }”, elige la versión y pulsa “{ upgrade-check }”.
        Revisa qué mods se desactivarían. Espera si algún mundo los necesita.
    .note = Si usas otro launcher, cambia la versión desde allí.
    .open = { tour-open } · { pages-tab-upgrade }

answers-tune = ¿Cómo encuentro un ajuste de un mod?
    .words = { settings-all-title } config opción parámetro buscar cambiar guardar
    .answer = Busca por nombre, clave o una palabra de la descripción.
    .steps = En “{ settings-all-title }”, escribe en “{ settings-search }” y elige el resultado.
        Cambia el valor, pulsa “{ settings-save }” y revisa los cambios antes de confirmar.
    .note = Prueba la clave original. Si falta el archivo, inicia una vez el juego con el mod.
    .open = { tour-open } · { settings-all-title }

answers-map = ¿Cómo veo el mapa de mi mundo?
    .words = { main-nav-home } partida terreno mapa dimensión 3d
    .answer = El mapa se genera a partir del terreno guardado en este ordenador.
    .steps = En “{ main-nav-home }”, elige un mundo en “{ pages-home-worlds }”.
        En “{ world-tab-map }”, elige la dimensión y acerca la vista. “{ world_map-3d }” muestra el relieve.
    .note = Las zonas sin explorar pueden estar vacías. Si falta el mundo, revisa la instalación y la carpeta.
    .open = { tour-open } · { main-nav-home }

answers-trim = ¿Cómo reduzco el tamaño del mundo?
    .words = { main-nav-home } recortar terreno regiones chunks borrar
    .answer = Se pierden las construcciones de las zonas eliminadas. El terreno se regenerará al volver.
    .steps = Cierra Minecraft. Abre el mundo en “{ main-nav-home }”, pulsa “{ world-tab-trim }” y revisa cada dimensión.
        Protege las construcciones con “{ world_trim-tool-keep }”. Pulsa “{ world_trim-go }” y revisa el plan antes de confirmar.
    .note = La copia en “{ history-title }” permite deshacer y sigue ocupando espacio. Borrarla es irreversible.
    .open = { tour-open } · { main-nav-home }

answers-disk = ¿Cómo libero espacio en disco?
    .words = { space-title } limpiar caché copias borrar lleno
    .answer = Mira primero qué ocupa espacio. Empieza por los registros antiguos que ya no necesites.
    .steps = En “{ space-title }”, espera el cálculo y busca “{ space-free-title }”.
        Revisa el grupo antes de “{ common-delete-forever }”. Pulsa “{ space-again }” para ver el resultado.
    .note = Cierra el juego si hay archivos en uso. Las copias eliminadas no se pueden recuperar y ya no podrás deshacer esos cambios.
    .open = { tour-open } · { space-title }

answers-packs = ¿Cómo instalo un paquete de recursos ZIP?
    .words = { pages-tab-packs } texturas sonidos archivo
    .answer = Modivi copia y activa el paquete conservando el original.
    .steps = Cierra el juego. En “{ main-nav-build }”, elige “{ pages-tab-packs }” y pulsa “{ pages-build-file-pack }”.
        Selecciona el ZIP y confirma la lista. Comprueba texturas o sonidos al iniciar.
    .note = Si no lo reconoce, busca pack.mcmeta en la raíz del ZIP. Puedes deshacer en “{ history-title }”.
    .open = { tour-open } · { pages-tab-packs }

answers-shaders = ¿Cómo activo los shaders?
    .words = { pages-tab-shaders } sombras luz iris gráficos zip
    .answer = Necesitas un mod compatible como Iris. Solo puede estar activo un paquete.
    .steps = Cierra el juego. En “{ main-nav-build }”, abre “{ pages-tab-shaders }” y pulsa “{ pages-build-file-shader }”.
        Confirma el ZIP, revisa el interruptor del paquete e inicia Minecraft.
    .note = Si nada cambia, revisa Iris y el cargador. Desactiva el paquete para comparar FPS.
    .open = { tour-open } · { pages-tab-shaders }

answers-data = ¿Dónde activo un paquete de datos?
    .words = { pages-tab-datapacks } datapack zip recetas mundo
    .answer = Cada mundo tiene sus propios paquetes. Se activan en Minecraft.
    .steps = En “{ main-nav-build }”, abre “{ pages-tab-datapacks }” y comprueba el mundo del archivo.
        Elige el paquete al crear el mundo. En uno existente usa /datapack list si se permiten comandos.
    .note = Arrastrar el ZIP a Modivi no lo instala. Comprueba la carpeta datapacks del mundo.
    .open = { tour-open } · { pages-tab-datapacks }

answers-share = ¿Cómo envío un modpack a un amigo?
    .words = { sharing-title } compartir recibir wifi código archivo imagen mrpack
    .answer = Usa la misma red Wi-Fi o envía un archivo o imagen por chat.
    .steps = En “{ sharing-title }”, elige “{ sharing-give }”. Revisa el contenido, pulsa “{ sharing-wifi-start }” y deja visible el código.
        En el otro ordenador, elige “{ sharing-take }” y “{ sharing-take-wifi-find }”. Compara el código y pulsa “{ sharing-take-get }”.
    .note = Si no aparece, revisa la red o envía un .mrpack para abrirlo con “{ sharing-take-file-choose }”.
    .open = { tour-open } · { sharing-title }

answers-server = ¿Por qué no puedo entrar al servidor?
    .words = { server-title } conectar dirección puerto rechazo amigo
    .answer = Compara tu versión y mods con los datos del servidor.
    .steps = En “{ server-title }”, elige un servidor o escribe la dirección y pulsa “{ server-address.check }”.
        Revisa la versión y los mods que falten. Repite la prueba tras corregirlos.
    .note = Sin respuesta, comprueba dirección y puerto. Si se ocultan los mods, una versión correcta no garantiza el acceso.
    .open = { tour-open } · { server-title }

answers-keys = ¿Cómo separo dos acciones de una tecla?
    .words = { keys-title } conflicto teclado controles cambiar atajo
    .answer = Reasigna una de las acciones simultáneas.
    .steps = Cierra el juego. En “{ keys-title }”, localiza el conflicto y pulsa “{ keys-change-button }”.
        Pulsa una tecla libre y elige “{ keys-change-ok }”. Funcionará la próxima vez que abras el juego.
    .note = Si faltan ajustes, inicia y cierra el juego una vez. Puedes deshacer en “{ history-title }”.
    .open = { tour-open } · { keys-title }

answers-setup = ¿Cómo oculto las actualizaciones beta?
    .words = { setup-title } modivi idioma tema aspecto canal alfa ajustes
    .answer = El canal cambia las recomendaciones futuras sin tocar archivos instalados.
    .steps = Abre “{ setup-title }” con el engranaje y elige “{ pages-tab-mods }”. El idioma y el tema están en “{ setupflow-look }”.
        En “{ setup-channel-title }”, elige “{ setup-channel-release }” y pulsa “{ setupflow-apply }”. La próxima comprobación mostrará versiones estables.
    .note = Si desaparece una actualización, quizá solo haya una beta. Espera o recupera el canal anterior.
    .open = { tour-open } · { setup-title }

answers-access = ¿Cómo agrando el texto y reduzco el movimiento?
    .words = { access-title } fuente zoom animación contraste accesibilidad
    .answer = Modivi tiene ajustes de pantalla propios.
    .steps = En “{ main-nav-more }”, abre “{ access-title }”. Aumenta “{ access-text }” y comprueba la lectura.
        Activa “{ access-calm }”. Prueba “{ access-contrast }” si el texto se confunde con el fondo.
    .note = Si las animaciones no vuelven, comprueba los efectos del sistema.
    .open = { tour-open } · { access-title }

answers-search = ¿Cómo abro una sección rápidamente?
    .words = { search-button } buscar ctrl k lupa archivo atajo
    .answer = La búsqueda global encuentra páginas, mods y ajustes. La ayuda tiene búsqueda propia.
    .steps = Cierra la ayuda. Pulsa “{ search-button }” o { $keys } y escribe una palabra.
        Elige con las flechas y pulsa Enter. Empieza con @sodium para limitar la búsqueda a ese mod.
    .note = Escribe tres letras para buscar ajustes. Sin resultados, comprueba la instalación.
    .open = { tour-open } · { search-button }
