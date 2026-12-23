# Textos de src/launcher/quiz.rs y quiz_view.rs. Las notas están en el archivo ruso.

quiz-title = Elegir mods
quiz-about = Un par de preguntas, y Modivi elige mods según cómo juegas. Instala solo lo que aún no tienes.
quiz-step = Paso { $n } de 2: { $name }
quiz-step-loader = Cargador
quiz-step-wishes = Qué quieres en el juego
quiz-next = Siguiente

quiz-loader-question = ¿Qué cargador de mods instalar?
quiz-loader-about = El cargador es lo que pone en marcha los mods. Cada mod está hecho para su cargador, así que de la elección depende qué mods puedes instalar.
quiz-mod-first = “{ $name }” necesita un cargador de mods, y este juego aún no tiene. Instala aquí el cargador y luego vuelve a “{ main-nav-catalog }” por el mod.
quiz-recommended = Recomendado
quiz-count = Mods para Minecraft { $mc } en Modrinth: { $count }.
quiz-count-most = La mayor cantidad de mods para Minecraft { $mc } en Modrinth: { $count }.
quiz-site = Sitio { $site }
quiz-fabric-first = Para las versiones nuevas del juego suele salir el primero: el día de su salida o antes.
quiz-fabric-modivi = Modivi lo instala solo, junto con Fabric API, y lo quita igual: con una sola entrada en “{ history-title }”.
quiz-fabric-guide = Cómo instalarlo y dónde buscar mods
quiz-neoforge-old = La mayor cantidad de mods para NeoForge está en Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Para él y para Forge están hechos muchos mods grandes de tecnología y magia: Create, Mekanism, Applied Energistics 2. Para las versiones nuevas del juego suelen salir más tarde.
quiz-neoforge-how = Se instala con su propio instalador desde el sitio de NeoForge. Cuando esté instalado, Modivi lo notará y volverá a estas preguntas.
quiz-quilt = Una rama de Fabric: pone en marcha la mayoría de los mods de Fabric, y los mods toman de él Fabric API. El cargador está en beta desde 2022; Quilt cerró su propia biblioteca, QSL, en diciembre de 2025. Modivi lo instala solo.
quiz-forge = El cargador del que en 2023 se separó NeoForge. Se necesita sobre todo para modpacks antiguos. Se instala con su propio instalador desde su sitio.
quiz-forge-old = La mayor cantidad de mods de Forge es para Minecraft 1.20.1: { $count }.
quiz-more-loaders = Dos cargadores más: Quilt y Forge
quiz-no-numbers = Ahora no se puede saber cuántos mods tiene cada uno: Modrinth no respondió.
quiz-loader-bar = Cargador: { $loader }

quiz-with = ¿Vas a jugar con otros?
    .hint = Si solo en Un jugador, no marques nada.
quiz-host = Mi mundo para amigos
    .text = En el juego es el botón “Abrir en LAN”: tus amigos entran por Wi-Fi cerca o por internet.
quiz-server = En un servidor
    .text = Un servidor de “Multijugador”. Algunos mods solo funcionan allí si el servidor también los tiene.
quiz-what = ¿Qué añadir?
    .hint = Puedes elegir varios.
quiz-faster = Más rápido
    .text = Más fotogramas, un juego más fluido.
quiz-prettier = Más bonito
    .text = Shaders: luz, sombras, agua y cielo.
quiz-handier = Más cómodo
    .text = Mapa, recetas, pistas, inventario.
quiz-new = Cosas nuevas en el juego
    .text = Criaturas, bloques, aventuras. Tus mundos empezarán a depender de estos mods.

quiz-list = Qué voy a instalar
quiz-group = { $wish }: { $n } de { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } de { $all }
quiz-group-none = { $wish }: no voy a instalar nada
quiz-looking = Miro qué ha salido para Minecraft { $mc }…
quiz-looking-new = Miro qué versión del juego encaja y qué ha salido para ella…
quiz-other-game = No hay { $loader } con Fabric API para Minecraft { $shown }, así que lo instalaré para Minecraft { $mc }.
quiz-failed = No se pudo preguntar a Modrinth: { $error }
quiz-is-off = Ya está, pero desactivado: lo activo
quiz-taken = Ya está: { $name }
quiz-refused = No se lleva bien con “{ $name }”
quiz-not-out = Aún no ha salido para { $mc }
quiz-unasked = No se pudo saber por Modrinth
quiz-needs-shaders = Necesita Iris: sin él el shader no se verá
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Qué es “{ $name }”: descripción e imágenes
quiz-none-out = Los mods de este conjunto aún no han salido para { $loader } { $mc }.
quiz-speed-page = Qué más puedes hacer: “{ speed-title }”
quiz-already = Ya está: { $names }
quiz-who-host = solo tú
    .tip = Tus amigos no tienen que instalarlo: entran sin este mod.
quiz-who-all = lo necesitan todos
    .tip = Solo funciona cuando lo tienen todos los que juegan juntos, y también el servidor.
quiz-server-about = Los mods de velocidad, mapa y recetas se admiten en cualquier servidor. Los mods con bloques nuevos tienen que ser los mismos que tiene el servidor: lo mostrará la revisión del servidor.
quiz-new-about = Hay miles de mods así, y es mejor elegirlos tú mismo. En “{ main-nav-catalog }” hay secciones “{ ui-category-adventure }”, “{ ui-category-mobs }”, “{ ui-category-worldgen }” y “{ ui-category-decoration }”.
quiz-new-find = Abrir “{ main-nav-catalog }”
quiz-api = Y Fabric API, la base que necesitan casi todos los mods de Fabric.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Base
quiz-api-row = Casi todos los mods de Fabric la necesitan: muchos no arrancan sin ella.
quiz-nothing-asked = Marca qué quieres en el juego.

quiz-mod-iris = Muestra shaders y funciona junto con Sodium.
quiz-mod-oculus = Muestra shaders en un juego con Forge.
quiz-mod-complementary = Un shader: luz suave, sombras, agua y nubes. Se activa enseguida; puedes desactivarlo en la lista “{ pages-tab-shaders }”.
quiz-mod-lights = La antorcha en la mano ilumina alrededor, no solo la que está colocada.
quiz-mod-minimap = Un mapa pequeño en la esquina de la pantalla.
quiz-mod-worldmap = Un mapa grande de todo lo que ya has explorado.
quiz-mod-jei = Recetas de todos los objetos: qué se fabrica con qué.
quiz-mod-jade = Una pista arriba en la pantalla: qué bloque o criatura tienes delante.
quiz-mod-appleskin = Muestra cuánto sacia la comida.
quiz-mod-mousetweaks = Mover objetos en el inventario más rápido, con el ratón y la rueda.
quiz-mod-zoomify = Acercar la vista como con un catalejo, con una tecla.
quiz-mod-e4mc = Da a tu mundo una dirección con la que tus amigos entran por internet, sin configurar el router. La conexión pasa por los servidores del autor del mod.
quiz-mod-voice = Voz con quienes juegan en tu mundo. Funciona en un mundo abierto en LAN por Wi-Fi cerca; la voz no pasa por e4mc. No está marcado solo: márcalo si quieres hablar por voz.
quiz-server-jei = En un servidor, las recetas solo se ven si JEI también está instalado allí.
quiz-server-minimap = Algunos servidores no permiten mostrar en el mapa a otros jugadores y criaturas.

quiz-bar-first = Primero instala { $loader }
quiz-by-hand = Descarga el instalador del sitio de { $loader }, ábrelo, elige { common-install-client } y confirma. El instalador es un archivo .jar; si no se abre, en el ordenador no hay Java, y entonces es más fácil elegir Fabric. Cuando el cargador esté instalado, Modivi lo notará y abrirá esta lista.
quiz-pick-fabric = Elegir Fabric

quiz-bar = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } para { $loader } y Minecraft { $mc }
quiz-install = Instalar { $n } { $n ->
        [one] mod
       *[other] mods
    }
    .tip = Todo entra como una sola entrada en “{ history-title }”, y vuelve atrás igual.
quiz-bar-none = Todo lo marcado ya está
quiz-see-list = Ver la lista

quiz-after = Después de instalar
    .catalog = Buscar más mods
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Los mods de estos conjuntos no añaden bloques ni objetos nuevos, así que tus mundos no dependen de ellos: cualquiera se puede desactivar después. Y si algo no te gusta, todo vuelve atrás en “{ history-title }”.
quiz-ask-check = Si instalas estos mods, puede que el juego no arranque

quiz-other-no-loader = Esta instancia no tiene cargador de mods. Lo instala { $launcher }: en los ajustes de esta instancia o en una instancia nueva con Fabric. Cuando el cargador esté allí, vuelve aquí y Modivi elegirá mods.
quiz-has-loader = Cargador: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = El cargador lo cambia { $launcher }, en los ajustes de la instancia.

quiz-offer = ¿Elegir más mods?
    .text = Un par de preguntas, y Modivi propone mods de velocidad, aspecto, comodidad y para jugar con amigos. Instala solo lo que aún no tienes.
    .later = Ahora no
    .never = No volver a preguntar

quiz-ask-new = ¿Empezar a jugar con mods?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = ¿Instalar { $n } { $n ->
        [one] mod
       *[other] mods
    }?
quiz-ok = Instalar
quiz-ask-what = Modivi instalará { $loader } { $version } para Minecraft { $mc } y añadirá al launcher la instalación “{ $name }”. El launcher la elegirá solo.
quiz-ask-download = El propio juego { $mc } lo descarga el launcher cuando pulses “{ starter-play }” en él, así que la primera vez tardará más de lo normal.
quiz-ask-close = Antes de esto cierra el launcher de Minecraft: un launcher abierto no verá la nueva instalación.
quiz-ask-open = El launcher de Minecraft está abierto ahora. Ciérralo y luego pulsa “{ quiz-ok }”.
quiz-mod-menu = Un botón “Mods” en el menú del juego, con todos los mods y sus ajustes.
