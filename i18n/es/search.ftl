# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Buscar
    .tip = Encuentra lo que sea: una página, un mod o uno de sus ajustes ({ $keys })
search-hint = ¿Qué buscas? Una página, un mod o un ajuste
search-start = Por ejemplo: “lento”, “Sodium”, “niebla” o “deshacer”.
search-nothing = No se encontró nada. Prueba con otra palabra, o busca en Modrinth.
search-reading = Leyendo los ajustes de los mods…
search-layout = Parece que estaba puesta otra distribución del teclado. Busco “{ $query }”.
search-group-places = Páginas y acciones
search-group-items = Instalado
search-more = { $n } más: mostrar
search-modrinth = Buscar “{ $query }” en Modrinth
    .sub = Mods nuevos para tu juego
search-keys-pick = elegir
search-keys-open = abrir
search-keys-close = cerrar
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Paquete de recursos
    [shader] Shader
    [datapack] Paquete de datos
    [plugin] Plugin
    [library] Biblioteca
   *[mod] Mod
}
search-off = desactivado
search-on-value = sí
search-off-value = no

## Where each place is in the window: under its name

search-spot-menu = Menú
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Mi juego: ¿se puede jugar?
    .words = inicio principal revisión problemas errores arreglar todo listo mundos puedo jugar
search-go-mods = Mis mods
    .words = modpack lista instalados activar desactivar quitar borrar bibliotecas ayudantes
search-go-updates = Actualizaciones
    .words = actualizar todo versiones nuevas desactualizados { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Mods desactivados
    .words = apagados desactivé no funcionan
search-go-packs = { pages-tab-packs }
    .words = texturas texture packs resource packs imágenes sonidos
search-go-shaders = { pages-tab-shaders }
    .words = sombras luz gráficos bonito Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapacks mundos
search-go-catalog = { main-nav-catalog }
    .words = mods nuevos catálogo descargar instalar añadir Modrinth paquetes de recursos shaders
search-go-crashes = { main-nav-crashes }
    .words = se cierra crash se cuelga no arranca no inicia error roto
search-go-more = { main-nav-more }
    .words = otro resto menú
search-go-upgrade = { pages-tab-upgrade }
    .words = actualizar el juego cambiar de versión Minecraft
search-go-speed = { speed-title }
    .words = lag lagea tirones fps lento acelerar rendimiento optimizar distancia de renderizado Sodium Lithium memoria RAM
search-go-keys = { keys-title }
    .words = controles atajos botones conflicto misma tecla dos acciones reasignar
search-go-server = { more-server }
    .words = servidor multijugador entrar conectar me deja entrar mods del servidor
search-go-own-server = { own_server-title }
    .words = servidor propio mi servidor carpeta del servidor server.properties eula mods del servidor sincronizar sincronización Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = dar enviar guardar archivo mrpack imagen Wi-Fi exportar lista de mods
search-go-take = Tomar el modpack de otro
    .words = recibir importar abrir archivo mrpack imagen Wi-Fi amigo
search-go-world = { world_share-title }
    .words = compartir mundo enviar mundo guardar mundo mapa amigo
search-go-history = { history-title }
    .words = historial deshacer revertir volver atrás copia de seguridad backup qué cambió
search-go-cleaning = { space-title }
    .words = espacio en disco liberar limpiar borrar viejo copias registros informes caché
search-go-access = { access-title }
    .words = accesibilidad texto grande letra pequeña se ve mal contraste alto contraste narrador lector de pantalla NVDA animación movimiento notificaciones mensajes
search-go-settings = Ajustes de Modivi
    .words = configuración opciones programa beta versiones
search-go-memory = { setup-memory-title }
    .words = RAM gigas gigabytes sin memoria asignar
search-go-language = Idioma
    .words = idioma de la ventana traducción español inglés
search-go-update = Versión y actualizaciones de Modivi
    .words = actualizar Modivi buscar actualizaciones versión número de versión qué versión beta nueva
search-go-playful = { setup-playful }
    .words = animaciones animación movimiento divertido vivo rebote chispas marcas desactivar animaciones
search-go-festive = { setup-festive }
    .words = festivo fiestas año nuevo invierno nieve navidad quitar la nieve desactivar
search-go-card = { setup-card-title }
    .words = tarjeta gráfica gráficos gpu nvidia geforce rtx intel amd radeon 3d fluido batería
search-go-parts = { setup-parts }
    .words = descarga descargar lenta se congela atascada se corta no descarga en partes
search-go-folder = { more-folder }
    .words = abrir carpeta .minecraft explorador archivos
search-go-tune = { settings-all-title }
    .words = configs config opciones de mods ajustes de shaders
search-go-tour = { setup-tour-title }
    .words = ayuda cómo usar consejos dónde está
search-go-play = Jugar
    .words = iniciar el juego arrancar launcher empezar
search-go-check = Revisar de nuevo
    .words = volver a revisar comprobar otra vez actualizar comprobar mods
search-go-quiz = { quiz-title }
    .words = cuestionario elegir qué instalar empezar a jugar con mods conjunto inicial Fabric NeoForge cargador mods para amigos shaders mapa
search-go-tips = { tour-tips }
    .words = consejos ayuda tutorial paseo grupos más mundo mapa
search-go-news = { tour-news }
    .words = novedades artículo qué hay de nuevo funciones capturas versión acerca de
search-go-support = { support-title }
    .words = apoyar ayudar estrella github enlace compartir donar donación ko-fi kofi patreon idea sugerir opinión
search-go-game = Elegir juego
    .words = versión del juego instalación launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = IA inteligencia artificial claude chatgpt codex mcp conectar
search-go-wait = { setup-wait-title }
    .words = esperar espera segundos temporizador cuenta atrás borrar enseguida botón no esperar

search-at-tip = Escribe @ y el nombre de un mod para buscar solo en él.
search-no-mod = No hay ningún mod instalado llamado “{ $name }”.
search-mod-nothing = No se encontró nada en este mod. Prueba otra palabra.
